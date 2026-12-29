//! Transient multi-zone building physics.
//!
//! Every transcendental function goes through `libm`, so native and WASM
//! builds produce the same bits.

pub mod model;
pub mod moisture;
pub mod optics;
pub mod safety;
pub mod scalar;
pub mod sim;
