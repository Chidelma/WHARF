use std::ffi::CStr;

pub struct UnixAccount;

impl UnixAccount {
    const BUFFER_LENGTH: usize = 4096;

    pub fn user() -> Option<String> {
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut buffer = vec![0 as libc::c_char; Self::BUFFER_LENGTH];
        let mut found = std::ptr::null_mut();
        let failed = unsafe {
            libc::getpwuid_r(
                libc::geteuid(),
                &raw mut entry,
                buffer.as_mut_ptr(),
                buffer.len(),
                &raw mut found,
            )
        };
        Self::name_of(failed, found, &entry)
    }

    fn name_of(
        failed: libc::c_int,
        found: *mut libc::passwd,
        entry: &libc::passwd,
    ) -> Option<String> {
        let usable = [failed == 0, !found.is_null(), !entry.pw_name.is_null()];
        if usable.contains(&false) {
            return None;
        }
        Some(
            unsafe { CStr::from_ptr(entry.pw_name) }
                .to_string_lossy()
                .into_owned(),
        )
    }
}
