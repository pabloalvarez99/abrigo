//! The same digest, exported for a WASM host. See `scripts/determinism.sh`.
#![allow(unsafe_code)] // only the `no_mangle` export

#[path = "digest/mod.rs"]
mod digest;

#[unsafe(no_mangle)]
pub extern "C" fn digest() -> u64 {
    digest::digest()
}
