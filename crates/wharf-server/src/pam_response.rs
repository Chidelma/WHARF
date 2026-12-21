use std::ffi::{c_char, c_int};

#[repr(C)]
pub struct PamResponse {
    pub text: *mut c_char,
    pub code: c_int,
}
