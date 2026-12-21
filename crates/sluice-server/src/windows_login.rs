use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::Security::{LOGON32_LOGON_NETWORK, LOGON32_PROVIDER_DEFAULT, LogonUserW};
use windows_sys::Win32::System::WindowsProgramming::GetUserNameW;

pub struct WindowsLogin;

impl WindowsLogin {
    const THIS_COMPUTER: &'static str = ".";
    const NAME_LENGTH: usize = 257;

    pub fn check(user: &str, password: &str) -> bool {
        let user = Self::wide(user);
        let domain = Self::wide(Self::THIS_COMPUTER);
        let password = Self::wide(password);
        let mut token = null_mut();
        let done = unsafe {
            LogonUserW(
                user.as_ptr(),
                domain.as_ptr(),
                password.as_ptr(),
                LOGON32_LOGON_NETWORK,
                LOGON32_PROVIDER_DEFAULT,
                &raw mut token,
            )
        };
        Self::close(done != 0, token)
    }

    pub fn user() -> Option<String> {
        let mut name = [0u16; Self::NAME_LENGTH];
        let mut length = u32::try_from(name.len()).unwrap_or_default();
        let done = unsafe { GetUserNameW(name.as_mut_ptr(), &raw mut length) };
        Self::name_of(done != 0, &name, length)
    }

    fn name_of(done: bool, name: &[u16], length: u32) -> Option<String> {
        if !done {
            return None;
        }
        let used = usize::try_from(length)
            .unwrap_or_default()
            .saturating_sub(1);
        Some(String::from_utf16_lossy(&name[..used.min(name.len())]))
    }

    fn close(done: bool, token: *mut std::ffi::c_void) -> bool {
        if done {
            unsafe { CloseHandle(token) };
        }
        done
    }

    fn wide(text: &str) -> Vec<u16> {
        OsStr::new(text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }
}
