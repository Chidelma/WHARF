use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::null_mut;

use crate::{PamAnswers, PamConversation, PamMessage, PamResponse};

pub struct PamLogin;

impl PamLogin {
    const SUCCESS: c_int = 0;
    const MEMORY_ERROR: c_int = 5;
    const PASSWORD_ITEM: c_int = 6;
    #[cfg(target_os = "macos")]
    const SERVICE: &'static CStr = c"checkpw";
    #[cfg(not(target_os = "macos"))]
    const SERVICE: &'static CStr = c"login";
    #[cfg(target_os = "macos")]
    const LIBRARIES: [&'static CStr; 2] = [c"/usr/lib/libpam.2.dylib", c"libpam.dylib"];
    #[cfg(not(target_os = "macos"))]
    const LIBRARIES: [&'static CStr; 2] = [c"libpam.so.0", c"libpam.so"];

    pub fn is_there() -> bool {
        !Self::library().is_null()
    }

    pub fn check(user: &str, password: &str) -> bool {
        Self::try_check(user, password) == Some(Self::SUCCESS)
    }

    fn try_check(user: &str, password: &str) -> Option<c_int> {
        let library = Self::library();
        let start: unsafe extern "C" fn(
            *const c_char,
            *const c_char,
            *const PamConversation,
            *mut *mut c_void,
        ) -> c_int = Self::find(library, c"pam_start")?;
        let steps: [unsafe extern "C" fn(*mut c_void, c_int) -> c_int; 2] = [
            Self::find(library, c"pam_authenticate")?,
            Self::find(library, c"pam_acct_mgmt")?,
        ];
        let end: unsafe extern "C" fn(*mut c_void, c_int) -> c_int =
            Self::find(library, c"pam_end")?;
        let set_item: unsafe extern "C" fn(*mut c_void, c_int, *const c_void) -> c_int =
            Self::find(library, c"pam_set_item")?;
        let answers = PamAnswers::new(user, password)?;
        let conversation = PamConversation {
            talk: Self::talk,
            data: std::ptr::from_ref(&answers).cast_mut().cast(),
        };
        let mut handle = null_mut();
        let started = unsafe {
            start(
                Self::SERVICE.as_ptr(),
                answers.user.as_ptr(),
                &raw const conversation,
                &raw mut handle,
            )
        };
        let ready = Self::give_password(started, handle, set_item, &answers);
        let result = Self::run(ready, handle, &steps);
        Self::finish(handle, end, result);
        Some(result)
    }

    fn give_password(
        started: c_int,
        handle: *mut c_void,
        set_item: unsafe extern "C" fn(*mut c_void, c_int, *const c_void) -> c_int,
        answers: &PamAnswers,
    ) -> c_int {
        match started {
            Self::SUCCESS => unsafe {
                set_item(
                    handle,
                    Self::PASSWORD_ITEM,
                    answers.password.as_ptr().cast(),
                )
            },
            other => other,
        }
    }

    fn run(
        started: c_int,
        handle: *mut c_void,
        steps: &[unsafe extern "C" fn(*mut c_void, c_int) -> c_int],
    ) -> c_int {
        steps.iter().fold(started, |result, step| match result {
            Self::SUCCESS => unsafe { step(handle, 0) },
            other => other,
        })
    }

    fn finish(
        handle: *mut c_void,
        end: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
        result: c_int,
    ) {
        if !handle.is_null() {
            unsafe { end(handle, result) };
        }
    }

    fn library() -> *mut c_void {
        Self::LIBRARIES
            .iter()
            .map(|name| unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) })
            .find(|library| !library.is_null())
            .unwrap_or(null_mut())
    }

    fn find<T: Copy>(library: *mut c_void, name: &CStr) -> Option<T> {
        let found = Self::symbol(library, name);
        (!found.is_null()).then(|| unsafe { std::mem::transmute_copy(&found) })
    }

    fn symbol(library: *mut c_void, name: &CStr) -> *mut c_void {
        match library.is_null() {
            true => null_mut(),
            false => unsafe { libc::dlsym(library, name.as_ptr()) },
        }
    }

    extern "C" fn talk(
        count: c_int,
        messages: *mut *const PamMessage,
        responses: *mut *mut PamResponse,
        data: *mut c_void,
    ) -> c_int {
        let count = usize::try_from(count).unwrap_or_default();
        let replies = unsafe { libc::calloc(count.max(1), size_of::<PamResponse>()) };
        let replies: *mut PamResponse = replies.cast();
        let answers: &PamAnswers = unsafe { &*data.cast_const().cast() };
        Self::answer(count, messages, replies, answers);
        Self::hand_over(replies, responses)
    }

    fn answer(
        count: usize,
        messages: *mut *const PamMessage,
        replies: *mut PamResponse,
        answers: &PamAnswers,
    ) {
        let usable = !replies.is_null() && !messages.is_null();
        (0..count).take_while(|_| usable).for_each(|index| unsafe {
            let message = &**messages.add(index);
            (*replies.add(index)).text = answers.reply_to(message.style);
        });
    }

    fn hand_over(replies: *mut PamResponse, responses: *mut *mut PamResponse) -> c_int {
        match replies.is_null() {
            true => Self::MEMORY_ERROR,
            false => {
                unsafe { *responses = replies };
                Self::SUCCESS
            }
        }
    }
}
