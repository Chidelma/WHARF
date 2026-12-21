#[derive(Debug)]
pub struct QuietErrors {
    #[cfg(windows)]
    previous: Option<u32>,
}

impl QuietErrors {
    #[cfg(windows)]
    pub fn start() -> Self {
        use windows_sys::Win32::System::Diagnostics::Debug::{
            SEM_FAILCRITICALERRORS, SetThreadErrorMode,
        };
        let mut previous = 0;
        let done = unsafe { SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut previous) };
        Self {
            previous: (done != 0).then_some(previous),
        }
    }

    #[cfg(not(windows))]
    pub fn start() -> Self {
        Self {}
    }
}

#[cfg(windows)]
impl Drop for QuietErrors {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Diagnostics::Debug::SetThreadErrorMode;
        if let Some(previous) = self.previous {
            unsafe { SetThreadErrorMode(previous, std::ptr::null_mut()) };
        }
    }
}
