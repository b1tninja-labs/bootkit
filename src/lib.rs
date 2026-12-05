#![doc = include_str!("../README.md")]

pub mod bls;
pub mod mbr;
pub mod sbat;

/// The name of this crate, as Cargo knows it.
#[must_use]
pub const fn name() -> &'static str {
    env!("CARGO_PKG_NAME")
}
