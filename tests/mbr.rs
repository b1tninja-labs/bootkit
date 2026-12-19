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
#[ignore = "mbr.isohybrid: not built, no primary source read; see ROADMAP.md"]
fn mbr_isohybrid() {}

#[cfg(not(feature = "mbr-records"))]
#[test]
#[ignore = "mbr.hybrid: needs the `mbr-records` feature (diskkit); run with --features mbr-records"]
fn mbr_hybrid() {}

#[cfg(feature = "mbr-records")]
mod hybrid {
    use bootkit::mbr;

    /// A sector with the 0xAA55 signature and the given `(slot, os_type, start, size)` records.
    fn sector(records: &[(usize, u8, u32, u32)]) -> [u8; 512] {
        let mut s = [0u8; 512];
        s[510] = 0x55;
        s[511] = 0xAA;
        for &(slot, os, start, size) in records {
            let at = 446 + slot * 16;
            s[at + 4] = os;
            s[at + 8..at + 12].copy_from_slice(&start.to_le_bytes());
            s[at + 12..at + 16].copy_from_slice(&size.to_le_bytes());
        }
        s
    }

    #[test]
    fn mbr_hybrid() {
        // protective record at slot 0 plus two real ones
        let s = sector(&[(0, 0xEE, 1, 100), (1, 0x83, 200, 50), (3, 0x07, 300, 10)]);
        let h = mbr::hybrid(&s).expect("hybrid");
        assert_eq!(h.protective, 0);
        assert_eq!(h.overlap, None);
        let others: Vec<_> = h
            .others()
            .map(|(i, r)| (i, r.os_type, r.starting_lba))
            .collect();
        assert_eq!(others, [(1, 0x83, 200), (3, 0x07, 300)]);
        assert_eq!(h.sector.records[0].size_in_lba, 100);

        // the protective record need not be first; it is excluded from `others` by index
        let s = sector(&[(0, 0x83, 200, 50), (2, 0xEE, 1, 100)]);
        let h = mbr::hybrid(&s).unwrap();
        assert_eq!(h.protective, 2);
        assert_eq!(h.others().map(|(i, _)| i).collect::<Vec<_>>(), [0]);

        // a second 0xEE record is another used record
        let s = sector(&[(0, 0xEE, 1, 100), (1, 0xEE, 500, 10)]);
        let h = mbr::hybrid(&s).unwrap();
        assert_eq!(h.others().map(|(i, _)| i).collect::<Vec<_>>(), [1]);

        // a longer buffer (a larger sector) is read the same way
        let mut big = vec![0u8; 4096];
        big[..512].copy_from_slice(&sector(&[(0, 0xEE, 1, 100), (1, 0x83, 200, 50)]));
        assert!(mbr::hybrid(&big).is_some());
    }

    /// Verified by running it: an unused (size 0) 0xEE record beside a used 0x83 record IS reported as a hybrid,
    /// and `protective` is the index of that unused 0xEE record, because `diskkit` picks the first record whose
    /// `OSType` is 0xEE without asking whether it is used.
    #[test]
    fn mbr_hybrid_unused_protective_record_is_still_the_protective_one() {
        let s = sector(&[(0, 0xEE, 0, 0), (1, 0x83, 200, 50)]);
        let h = mbr::hybrid(&s).expect("reported as hybrid");
        assert_eq!(h.protective, 0);
        assert!(!h.sector.records[0].is_used());
        assert_eq!(h.others().map(|(i, _)| i).collect::<Vec<_>>(), [1]);

        // With a used 0xEE record later, the first (unused) one is still `protective`; the used one is "other".
        let s = sector(&[(0, 0xEE, 1, 0), (2, 0xEE, 1, 100), (1, 0x83, 200, 50)]);
        let h = mbr::hybrid(&s).unwrap();
        assert_eq!(h.protective, 0);
        assert_eq!(h.others().map(|(i, _)| i).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn mbr_hybrid_is_not_reported_for_other_layouts() {
        // a well-formed protective MBR
        assert_eq!(mbr::hybrid(&sector(&[(0, 0xEE, 1, 0xFFFF_FFFF)])), None);
        // an ordinary MBR with no 0xEE record
        assert_eq!(
            mbr::hybrid(&sector(&[(0, 0x83, 2048, 100), (1, 0x07, 4096, 100)])),
            None
        );
        // an unused record (type 0 or size 0) beside the protective one is not a real record
        assert_eq!(
            mbr::hybrid(&sector(&[(0, 0xEE, 1, 100), (1, 0x00, 200, 50)])),
            None
        );
        assert_eq!(
            mbr::hybrid(&sector(&[(0, 0xEE, 1, 100), (1, 0x83, 200, 0)])),
            None
        );
        // an empty sector
        assert_eq!(mbr::hybrid(&sector(&[])), None);
        // no signature, and short input
        let mut s = sector(&[(0, 0xEE, 1, 100), (1, 0x83, 200, 50)]);
        s[511] = 0;
        assert_eq!(mbr::hybrid(&s), None);
        s[511] = 0xAA;
        assert!(mbr::hybrid(&s).is_some());
        assert_eq!(mbr::hybrid(&s[..511]), None);
        assert_eq!(mbr::hybrid(&[]), None);
    }

    #[test]
    fn mbr_hybrid_hostile() {
        // overlapping records are reported, not rejected
        let s = sector(&[(0, 0xEE, 1, 1000), (1, 0x83, 500, 100)]);
        let h = mbr::hybrid(&s).unwrap();
        assert_eq!(h.overlap, Some((0, 1)));
        // disjoint records report no overlap
        let s = sector(&[(0, 0xEE, 1, 1000), (1, 0x83, 1001, 100)]);
        assert_eq!(mbr::hybrid(&s).unwrap().overlap, None);
        // ranges that would overflow 32 bits are fine: sizes are never used to allocate or index
        let s = sector(&[(0, 0xEE, u32::MAX, u32::MAX), (1, 0x83, u32::MAX, u32::MAX)]);
        let h = mbr::hybrid(&s).unwrap();
        assert_eq!(h.overlap, Some((0, 1)));
        // every prefix of a hybrid sector, and every filler byte, is answered without a panic
        let good = sector(&[(0, 0xEE, 1, 100), (1, 0x83, 200, 50)]);
        for n in 0..=512 {
            assert_eq!(mbr::hybrid(&good[..n]).is_some(), n == 512, "prefix {n}");
        }
        for fill in [0x00u8, 0x01, 0x55, 0xAA, 0xEE, 0xFF] {
            let mut s = [fill; 512];
            s[510] = 0x55;
            s[511] = 0xAA;
            let _ = mbr::hybrid(&s);
        }
    }
}
