use std::ffi::{c_char, c_int};

#[repr(C)]
pub struct PamMessage {
    pub style: c_int,
    pub text: *const c_char,
}
