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

// The answer packs a pointer into 32 bits, as in WebAssembly, so these only build for 32-bit
// targets: `scripts/miri.sh` runs them there under Miri, every night.
#[cfg(all(test, target_pointer_width = "32"))]
mod tests {
    use super::{abrigo_alloc, abrigo_call, abrigo_free};

    /// What the web worker does: reserve, write, call, copy the answer out, free both.
    fn ask(request: &[u8]) -> String {
        let len = request.len();
        let ptr = abrigo_alloc(len);
        // SAFETY: `ptr` is a fresh buffer of `len` bytes.
        unsafe { std::ptr::copy_nonoverlapping(request.as_ptr(), ptr, len) };
        // SAFETY: `ptr..ptr + len` was just written and is still alive.
        let packed = unsafe { abrigo_call(ptr, len) };
        // SAFETY: handed out by `abrigo_alloc`, freed once.
        unsafe { abrigo_free(ptr, len) };
        let (answer, answer_len) = ((packed >> 32) as usize as *mut u8, packed as u32 as usize);
        // SAFETY: the module says this is its live answer buffer.
        let text = unsafe { std::slice::from_raw_parts(answer, answer_len) }.to_vec();
        // SAFETY: handed out by `abrigo_call`, freed once.
        unsafe { abrigo_free(answer, answer_len) };
        String::from_utf8(text).expect("answers are UTF-8")
    }

    #[test]
    fn answers_cross_the_border_whole() {
        assert_eq!(
            ask(br#"{"v":1,"op":"nope"}"#),
            r#"{"error":"unknown_op","ok":false}"#
        );
        assert_eq!(ask(br#"{"v":2}"#), r#"{"error":"bad_version","ok":false}"#);
    }

    #[test]
    fn broken_and_empty_requests_cross_it_too() {
        for request in [&b""[..], b"{", &[0xff, 0x00, 0xfe]] {
            assert_eq!(ask(request), r#"{"error":"bad_json","ok":false}"#);
        }
    }

    #[test]
    fn a_long_answer_crosses_it() {
        assert!(ask(br#"{"v":1,"op":"catalog"}"#).len() > 1000);
    }
}
