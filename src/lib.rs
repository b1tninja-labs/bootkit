//! Read-only, sans-I/O examiner for boot artifacts: BIOS boot code, Windows boot manager and BCD entries, Linux unified kernel images and boot entries, shim and SBAT metadata

/// The name of this crate, as Cargo knows it.
#[must_use]
pub const fn name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

#[cfg(test)]
mod tests {
    #[test]
    fn name_is_the_package_name() {
        assert_eq!(super::name(), "bootkit");
    }
}
