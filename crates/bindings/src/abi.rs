//! The raw exports. The only unsafe code in the workspace: buffers crossing the WASM border.
#![allow(unsafe_code)]

fn into_raw(bytes: Vec<u8>) -> (*mut u8, usize) {
    let len = bytes.len();
    (Box::into_raw(bytes.into_boxed_slice()).cast(), len)
}

/// Reserves `len` bytes for the caller to write a request into.
#[unsafe(no_mangle)]
pub extern "C" fn abrigo_alloc(len: usize) -> *mut u8 {
    into_raw(vec![0; len]).0
}

/// Releases a buffer from `abrigo_alloc` or `abrigo_call`.
///
/// # Safety
/// `ptr` and `len` must be exactly one buffer handed out by this module, not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn abrigo_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller guarantees this is a live boxed slice of that length.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// Answers the request at `ptr..ptr + len`; returns `answer_ptr << 32 | answer_len`.
///
/// # Safety
/// `ptr` and `len` must describe an initialised buffer that stays alive during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn abrigo_call(ptr: *const u8, len: usize) -> u64 {
    // SAFETY: the caller guarantees the range is valid for reads.
    let request = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (answer, answer_len) = into_raw(crate::handle(request).into_bytes());
    ((answer as usize as u64) << 32) | answer_len as u64
}
