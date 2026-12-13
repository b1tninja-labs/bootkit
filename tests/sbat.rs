//! Built rows have tests; the others are stubs that stay `#[ignore]` with their row id until built, never deleted.

use bootkit::sbat::{self, SbatError};

#[test]
fn sbat_csv() {
    // Examples printed in shim SBAT.md: a .sbat section and a SbatLevel payload.
    let sbat = b"sbat,1,SBAT Version,sbat,1,https://github.com/rhboot/shim/blob/main/SBAT.md\n\
        grub.debian,2,Debian,grub2,2.04-13,https://packages.debian.org/source/sid/grub2\n";
    let v = sbat::parse(sbat).unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].component, "sbat");
    assert_eq!(v[0].generation, 1);
    assert_eq!(v[0].vendor_name, Some("SBAT Version"));
    assert_eq!(v[1].component, "grub.debian");
    assert_eq!(v[1].generation, 2);
    assert_eq!(v[1].package_name, Some("grub2"));
    assert_eq!(v[1].version, Some("2.04-13"));
    assert_eq!(
        v[1].url,
        Some("https://packages.debian.org/source/sid/grub2")
    );

    let level = sbat::parse(b"sbat,1\nshim,1\ngrub,2\ngrub.fedora,2\n").unwrap();
    assert_eq!(level.len(), 4);
    assert_eq!(level[3].component, "grub.fedora");
    assert_eq!(level[3].generation, 2);
    assert_eq!(level[3].vendor_name, None);

    // section padding is ignored; an extra comma stays in the url
    let padded = sbat::parse(b"a,1,v,p,1,http://x/?a,b\n\0\0\0").unwrap();
    assert_eq!(padded.len(), 1);
    assert_eq!(padded[0].url, Some("http://x/?a,b"));

    assert_eq!(sbat::parse(b"grub\n"), Err(SbatError::MissingGeneration(1)));
    assert_eq!(
        sbat::parse(b"sbat,1\ngrub,x\n"),
        Err(SbatError::BadGeneration(2))
    );
    assert_eq!(sbat::parse(b",1\n"), Err(SbatError::EmptyComponent(1)));
    assert_eq!(
        sbat::parse("g,1,\u{e9}\n".as_bytes()),
        Err(SbatError::NotAscii)
    );
    assert_eq!(sbat::parse(b"").unwrap().len(), 0);
}

#[test]
#[ignore = "sbat.section: not built; see ROADMAP.md"]
fn sbat_section() {}

#[test]
fn sbat_level() {
    // The payloads printed in shim SBAT.md, "UEFI SBAT Variable content".
    let start = sbat::parse_level(b"sbat,1\nshim,1\ngrub,1\ngrub.fedora,2\n").unwrap();
    assert_eq!(start.format_generation(), Some(1));
    let seen: Vec<_> = start
        .minimums
        .iter()
        .map(|m| (m.name, m.generation, m.rest, m.product_specific()))
        .collect();
    assert_eq!(
        seen,
        [
            ("sbat", 1, None, None),
            ("shim", 1, None, None),
            ("grub", 1, None, None),
            ("grub.fedora", 2, None, Some(("grub", "fedora"))),
        ]
    );
    let reduced = sbat::parse_level(b"sbat,1\nshim,1\ngrub,3\n").unwrap();
    assert_eq!(reduced.minimums.len(), 3);
    assert_eq!(reduced.minimums[2].generation, 3);

    // not in the examples: further fields are kept as written; padding is ignored
    let more = sbat::parse_level(b"grub,4,x,y\nsbat,7\n\0\0").unwrap();
    assert_eq!(more.minimums[0].rest, Some("x,y"));
    assert_eq!(more.format_generation(), Some(7));
    // no `sbat` line, repeated names kept, dots at the edges are not a product
    let odd = sbat::parse_level(b".a,1\nb.,1\nc.d.e,1\nc.d.e,2\n").unwrap();
    assert_eq!(odd.format_generation(), None);
    assert_eq!(odd.minimums.len(), 4);
    assert_eq!(odd.minimums[0].product_specific(), None);
    assert_eq!(odd.minimums[1].product_specific(), None);
    assert_eq!(odd.minimums[2].product_specific(), Some(("c", "d.e")));

    assert_eq!(
        sbat::parse_level(b"sbat,1\ngrub\n"),
        Err(SbatError::MissingGeneration(2))
    );
    assert_eq!(
        sbat::parse_level(b"grub,-1\n"),
        Err(SbatError::BadGeneration(1))
    );
    assert_eq!(sbat::parse_level(&[0xFF]), Err(SbatError::NotAscii));
}

#[test]
#[ignore = "sbat.grub: not built; see ROADMAP.md"]
fn sbat_grub() {}
