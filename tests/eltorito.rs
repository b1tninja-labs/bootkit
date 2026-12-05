//! Built rows have tests; the others are stubs that stay `#[ignore]` with their row id until built, never deleted.
//! Vectors are built by hand from the figures of the El Torito specification (docs/sources.md), not captured.

use bootkit::eltorito::{self, ElToritoError, Entry};

fn boot_record(catalog: u32) -> Vec<u8> {
    let mut d = vec![0u8; 2048];
    d[1..6].copy_from_slice(b"CD001");
    d[6] = 1;
    d[7..30].copy_from_slice(b"EL TORITO SPECIFICATION");
    d[0x47..0x4B].copy_from_slice(&catalog.to_le_bytes());
    d
}

fn validation(platform: u8) -> [u8; 32] {
    let mut r = [0u8; 32];
    r[0] = 1;
    r[1] = platform;
    r[4..11].copy_from_slice(b"ACME CD");
    r[0x1E] = 0x55;
    r[0x1F] = 0xAA;
    let sum = r.chunks_exact(2).fold(0u16, |a, w| {
        a.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    r[0x1C..0x1E].copy_from_slice(&0u16.wrapping_sub(sum).to_le_bytes());
    r
}

fn boot_entry(indicator: u8, media: u8, segment: u16, count: u16, rba: u32) -> [u8; 32] {
    let mut r = [0u8; 32];
    r[0] = indicator;
    r[1] = media;
    r[2..4].copy_from_slice(&segment.to_le_bytes());
    r[4] = 0xEF;
    r[6..8].copy_from_slice(&count.to_le_bytes());
    r[8..12].copy_from_slice(&rba.to_le_bytes());
    r
}

#[test]
fn eltorito_record() {
    let d = boot_record(0x1234);
    assert_eq!(
        eltorito::parse_boot_record(&d).unwrap().catalog_sector,
        0x1234
    );
    for (offset, value) in [(0usize, 1u8), (1, b'X'), (6, 2), (7, b'e'), (0x26, 1)] {
        let mut bad = d.clone();
        bad[offset] = value;
        assert_eq!(
            eltorito::parse_boot_record(&bad),
            Err(ElToritoError::NotBootRecord),
            "offset {offset}"
        );
    }
    assert_eq!(
        eltorito::parse_boot_record(&d[..0x4A]),
        Err(ElToritoError::TooShort)
    );
    assert!(eltorito::parse_boot_record(&d[..0x4B]).is_ok());
}

#[test]
fn eltorito_validation() {
    let v = validation(0);
    let cat = eltorito::parse_catalog(&v).unwrap();
    assert_eq!(cat.validation.platform_id, 0);
    assert_eq!(&cat.validation.id_string[..7], b"ACME CD");
    assert_eq!(cat.entries.len(), 0);
    for (offset, value) in [(0usize, 2u8), (0x1E, 0x56), (0x1F, 0xAB), (4, b'Z')] {
        let mut bad = v;
        bad[offset] = value;
        assert_eq!(
            eltorito::parse_catalog(&bad),
            Err(ElToritoError::BadValidation),
            "offset {offset}"
        );
    }
    assert_eq!(
        eltorito::parse_catalog(&v[..31]),
        Err(ElToritoError::TooShort)
    );
}

#[test]
fn eltorito_entry() {
    let mut cat = Vec::new();
    cat.extend_from_slice(&validation(0));
    cat.extend_from_slice(&boot_entry(0x88, 0x04, 0, 4, 27));
    cat.extend_from_slice(&boot_entry(0x00, 0x02, 0x07C0, 2880, 99));
    let c = eltorito::parse_catalog(&cat).unwrap();
    let Entry::Boot(b) = c.entries[0] else {
        panic!("boot entry expected")
    };
    assert_eq!(
        (
            b.indicator,
            b.media_type,
            b.load_segment,
            b.sector_count,
            b.load_rba
        ),
        (0x88, 4, 0, 4, 27)
    );
    assert_eq!(b.system_type, 0xEF);
    assert!(!b.is_section_entry && b.selection_criteria_type.is_none() && !b.continuation);
    let Entry::Boot(n) = c.entries[1] else {
        panic!("boot entry expected")
    };
    assert_eq!(
        (
            n.indicator,
            n.media_type,
            n.load_segment,
            n.sector_count,
            n.load_rba
        ),
        (0, 2, 0x07C0, 2880, 99)
    );
    // reserved high nibble of the media byte is ignored, bit 5 is the continuation flag
    let mut cat2 = validation(0).to_vec();
    cat2.extend_from_slice(&boot_entry(0x88, 0xF1, 1, 1, 1));
    let Entry::Boot(m) = eltorito::parse_catalog(&cat2).unwrap().entries[0] else {
        panic!()
    };
    assert_eq!(m.media_type, 1);
}
#[test]
fn eltorito_entry_continuation_bit() {
    let mut cat = validation(0).to_vec();
    cat.extend_from_slice(&boot_entry(0x88, 0x21, 1, 1, 1));
    let Entry::Boot(m) = eltorito::parse_catalog(&cat).unwrap().entries[0] else {
        panic!()
    };
    assert!(m.continuation);
    assert_eq!(m.media_type, 1);
}

#[test]
fn eltorito_section() {
    let mut header = [0u8; 32];
    header[0] = 0x91;
    header[1] = 0;
    header[2] = 2;
    header[4..8].copy_from_slice(b"LANG");
    let mut ext = [0u8; 32];
    ext[0] = 0x44;
    ext[1] = 0x20;
    let mut cat = validation(0).to_vec();
    cat.extend_from_slice(&boot_entry(0x88, 0, 0, 4, 20)); // initial/default
    cat.extend_from_slice(&header);
    let mut sec = boot_entry(0x88, 0x20, 0, 1, 30);
    sec[12] = 1;
    cat.extend_from_slice(&sec);
    cat.extend_from_slice(&ext);
    cat.extend_from_slice(&boot_entry(0x88, 0, 0, 1, 40));
    cat.extend_from_slice(&boot_entry(0x88, 0, 0, 1, 50)); // after the two section entries: not one
    cat.extend_from_slice(&[0u8; 32]);
    cat.extend_from_slice(&[0x77; 32]);
    let c = eltorito::parse_catalog(&cat).unwrap();
    assert_eq!(c.entries.len(), 8);
    let Entry::Boot(d) = c.entries[0] else {
        panic!()
    };
    assert!(!d.is_section_entry);
    let Entry::Header(h) = c.entries[1] else {
        panic!()
    };
    assert_eq!((h.indicator, h.entry_count), (0x91, 2));
    assert_eq!(&h.id_string[..4], b"LANG");
    let Entry::Boot(s1) = c.entries[2] else {
        panic!()
    };
    assert!(s1.is_section_entry && s1.continuation);
    assert_eq!(s1.selection_criteria_type, Some(1));
    assert_eq!(c.entries[3], Entry::Extension { more: true });
    let Entry::Boot(s2) = c.entries[4] else {
        panic!()
    };
    assert!(s2.is_section_entry);
    let Entry::Boot(after) = c.entries[5] else {
        panic!()
    };
    assert!(
        !after.is_section_entry,
        "only the counted entries belong to the header"
    );
    assert_eq!(c.entries[6], Entry::Empty);
    assert_eq!(c.entries[7], Entry::Unknown(0x77));
}

#[test]
fn eltorito_hostile() {
    let mut cat = validation(0).to_vec();
    for i in 0u8..40 {
        let mut r = [0u8; 32];
        r[0] = [0x88, 0x90, 0x91, 0x44, 0x00, 0x13][usize::from(i) % 6];
        r[2] = 0xFF;
        r[3] = 0xFF;
        r[12] = i;
        cat.extend_from_slice(&r);
    }
    let rec = boot_record(u32::MAX);
    for n in 0..=cat.len() {
        let _ = eltorito::parse_catalog(&cat[..n]);
    }
    for n in 0..=rec.len() {
        let _ = eltorito::parse_boot_record(&rec[..n]);
    }
    // a header that claims 65535 entries does not allocate or loop past the data
    assert!(eltorito::parse_catalog(&cat).unwrap().entries.len() <= 40);
    assert_eq!(
        eltorito::parse_boot_record(&rec).unwrap().catalog_sector,
        u32::MAX
    );
}
