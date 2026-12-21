use std::ffi::{c_int, c_void};

use crate::{PamMessage, PamResponse};

#[repr(C)]
pub struct PamConversation {
    pub talk:
        extern "C" fn(c_int, *mut *const PamMessage, *mut *mut PamResponse, *mut c_void) -> c_int,
    pub data: *mut c_void,
}
