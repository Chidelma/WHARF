use std::ffi::{CString, c_char, c_int};

pub struct PamAnswers {
    pub user: CString,
    pub password: CString,
}

impl PamAnswers {
    const HIDDEN_QUESTION: c_int = 1;
    const SHOWN_QUESTION: c_int = 2;

    pub fn new(user: &str, password: &str) -> Option<Self> {
        Some(Self {
            user: CString::new(user).ok()?,
            password: CString::new(password).ok()?,
        })
    }

    pub fn reply_to(&self, style: c_int) -> *mut c_char {
        match style {
            Self::HIDDEN_QUESTION => Self::copy(&self.password),
            Self::SHOWN_QUESTION => Self::copy(&self.user),
            _ => std::ptr::null_mut(),
        }
    }

    fn copy(text: &CString) -> *mut c_char {
        unsafe { libc::strdup(text.as_ptr()) }
    }
}
