//! Built rows have tests; the others are stubs that stay `#[ignore]` with their row id until built, never deleted.

use bootkit::mbr::{self, MbrError};

#[test]
fn mbr_code_region() {
    let mut sector = [0u8; 512];
    for (i, b) in sector.iter_mut().enumerate().take(440) {
        *b = u8::try_from(i % 251).unwrap();
    }
    sector[440] = 0xEE; // disk signature byte: not part of the code
    sector[510] = 0x55;
    sector[511] = 0xAA;
    let code = mbr::boot_code(&sector).unwrap();
    assert_eq!(code.len(), 440);
    assert_eq!(code, &sector[..440]);
    sector[511] = 0x00;
    assert_eq!(mbr::boot_code(&sector), Err(MbrError::BadSignature));
    assert_eq!(mbr::boot_code(&sector[..511]), Err(MbrError::TooShort));
    // a longer buffer (a larger sector) still yields the first 440 bytes
    let mut big = vec![0u8; 4096];
    big[510] = 0x55;
    big[511] = 0xAA;
    assert_eq!(mbr::boot_code(&big).unwrap().len(), 440);
}

#[test]
fn mbr_code_empty() {
    let mut code = [0u8; 440];
    assert!(mbr::is_empty(&code));
    assert_eq!(mbr::code_extent(&code), None);
    code[7] = 1;
    code[300] = 9;
    assert!(!mbr::is_empty(&code));
    assert_eq!(mbr::code_extent(&code), Some((7, 300)));
    code[439] = 2;
    assert_eq!(mbr::code_extent(&code), Some((7, 439)));
}

#[test]
fn mbr_code_digest() {
    let code = [3u8; 440];
    // a caller-supplied "hash": the crate must pass exactly the 440 code bytes
    let got = mbr::digest_with(&code, |bytes| {
        (
            bytes.len(),
            bytes.iter().map(|&b| u32::from(b)).sum::<u32>(),
        )
    });
    assert_eq!(got, (440, 1320));
}

#[test]
#[ignore = "mbr.code.known: not built; see ROADMAP.md"]
fn mbr_code_known() {}

#[test]
#[ignore = "mbr.hybrid: not built; see ROADMAP.md"]
fn mbr_hybrid() {}
