//! Prints the digest of the native build. See `scripts/determinism.sh`.

#[path = "digest/mod.rs"]
mod digest;

fn main() {
    println!("{} {}", digest::digest(), digest::CASES);
}
