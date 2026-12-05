//! The boot-code region of a master boot record.
//!
//! The container (disk signature at 440, partition records at 446, signature `0xAA55` at 510) is
//! UEFI 2.11 5.2.1 Tables 5.1 and 5.3; partition records belong to `diskkit` and are not read
//! here. No source read specifies what the code does, so this module reports extents and
//! emptiness only, and hands the bytes to a caller-supplied digest function.

/// Length of the boot-code region: the 440 bytes before the disk signature.
///
/// UEFI 2.11 Table 5.1 prints 424; the same chapter's C structure and Table 5.3 say 440.
pub const BOOT_CODE_LEN: usize = 440;

/// Length of a sector this module accepts.
pub const SECTOR_LEN: usize = 512;

const SIGNATURE_OFFSET: usize = 510;

/// Why a sector was not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MbrError {
    /// Fewer than 512 bytes were supplied.
    TooShort,
    /// Bytes 510 and 511 are not `0x55 0xAA`.
    BadSignature,
}

/// The boot-code region of `sector` (its first 440 bytes), borrowed.
///
/// Only the length and the `0xAA55` signature are checked; the records are not parsed.
///
/// # Errors
///
/// [`MbrError::TooShort`] when `sector` has fewer than 512 bytes, [`MbrError::BadSignature`]
/// when bytes 510 and 511 are not `0x55 0xAA`.
pub fn boot_code(sector: &[u8]) -> Result<&[u8], MbrError> {
    let sig = sector
        .get(SIGNATURE_OFFSET..SECTOR_LEN)
        .ok_or(MbrError::TooShort)?;
    if sig != [0x55, 0xAA] {
        return Err(MbrError::BadSignature);
    }
    Ok(&sector[..BOOT_CODE_LEN])
}

/// The offsets of the first and last non-zero byte of `code`, or `None` when all zero.
#[must_use]
pub fn code_extent(code: &[u8]) -> Option<(usize, usize)> {
    let first = code.iter().position(|&b| b != 0)?;
    let last = code.iter().rposition(|&b| b != 0)?;
    Some((first, last))
}

/// True when every byte of `code` is zero.
#[must_use]
pub fn is_empty(code: &[u8]) -> bool {
    code_extent(code).is_none()
}

/// Run a caller-supplied digest over the boot code. The crate holds no hash implementation.
pub fn digest_with<T>(code: &[u8], hash: impl FnOnce(&[u8]) -> T) -> T {
    hash(code)
}
