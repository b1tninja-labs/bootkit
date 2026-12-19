//! The boot-code region of a master boot record.
//!
//! The container (disk signature at 440, partition records at 446, signature `0xAA55` at 510) is
//! UEFI 2.11 5.2.1 Tables 5.1 and 5.3; partition records belong to `diskkit` and are not read
//! here. No source read specifies what the code does, so this module reports extents and
//! emptiness only, and hands the bytes to a caller-supplied digest function.
//!
//! With the `mbr-records` feature (off by default, because `diskkit` is a `std` crate) `hybrid`
//! reports a protective MBR that also carries other used records, reading every record through
//! `diskkit` and never here.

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

/// A protective MBR that also carries other used partition records.
///
/// UEFI 2.11 5.2.3 Table 5.3 says a protective MBR holds one protective record and "three partition
/// records each set to zero"; the word "hybrid" is not in that chapter. This value reports the
/// observed departure from that table and nothing more: it does not say why the records are there,
/// which firmware or tool wrote them, or whether any of them is bootable or consistent with the GPT.
///
/// The record fields come from `diskkit`, whose byte order for the two LBA fields is unverified
/// (`docs/sources.md`).
#[cfg(feature = "mbr-records")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hybrid {
    /// The sector as `diskkit` read it: disk signature and the four records in on-disk order.
    pub sector: diskkit::mbr::Sector,
    /// Index (0 to 3) of the first record whose `OSType` is 0xEE.
    pub protective: usize,
    /// The indices of the first two used records that share a block, in on-disk order, found without
    /// knowing the disk size. `None` when no two used records overlap.
    pub overlap: Option<(usize, usize)>,
}

#[cfg(feature = "mbr-records")]
impl Hybrid {
    /// The used records other than the one at [`Hybrid::protective`], with their indices, in on-disk
    /// order. A second 0xEE record is listed here.
    pub fn others(&self) -> impl Iterator<Item = (usize, &diskkit::mbr::Record)> {
        let skip = self.protective;
        self.sector
            .records
            .iter()
            .enumerate()
            .filter(move |&(i, r)| i != skip && r.is_used())
    }
}

/// Report block 0 as a hybrid MBR when it carries a 0xEE record and at least one other used record.
///
/// Returns `None` for everything else: fewer than 512 bytes, a missing `0xAA55` signature, an MBR with
/// no 0xEE record, and a protective MBR with no other used record (well formed or not). A record whose
/// `OSType` or `SizeInLBA` is zero is not used, so it does not make a hybrid. The 0xEE record itself need not
/// be used: an unused 0xEE record (size zero) beside a used record is reported, and [`Hybrid::protective`] is
/// its index, since `diskkit` takes the first 0xEE-typed record. Nothing here reads a
/// record itself, allocates, or uses a declared size; the verdict is `diskkit`'s
/// (`diskkit::probe::check_protective`).
#[cfg(feature = "mbr-records")]
#[must_use]
pub fn hybrid(lba0: &[u8]) -> Option<Hybrid> {
    use diskkit::mbr::{Error, OS_TYPE_PROTECTIVE, Sector};
    use diskkit::probe::{Protection, check_protective};

    if check_protective(lba0) != Protection::Hybrid {
        return None;
    }
    let sector = Sector::parse(lba0).ok()?;
    let protective = sector
        .records
        .iter()
        .position(|r| r.os_type == OS_TYPE_PROTECTIVE)?;
    // With no disk size known, `u64::MAX` makes `validate` report overlap only: two 32-bit fields
    // always fit.
    let overlap = match sector.validate(u64::MAX) {
        Err(Error::Overlap { first, second }) => Some((first, second)),
        _ => None,
    };
    Some(Hybrid {
        sector,
        protective,
        overlap,
    })
}
