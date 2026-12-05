//! Stubs for ROADMAP.md rows. Each stays `#[ignore]` with its row id until the row is built; never delete one.

#[test]
fn hostile_noio() {
    // The library is `no_std`; its sources must not name std, I/O, clocks, randomness or unsafe.
    let forbidden = [
        "std::",
        "File",
        "TcpStream",
        "process::",
        "SystemTime",
        "Instant",
        "unsafe",
        "rand",
    ];
    for dir in ["src"] {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
                for word in forbidden {
                    assert!(
                        !line.contains(word),
                        "{}: `{word}` in `{line}`",
                        path.display()
                    );
                }
            }
        }
    }
    let lib = std::fs::read_to_string("src/lib.rs").unwrap();
    assert!(lib.contains("#![no_std]"));
}

#[test]
fn hostile_truncate() {
    let entry = b"title t\nlinux /k\ninitrd /i\n";
    let sbat_text = b"sbat,1,SBAT Version,sbat,1,u\ngrub,2,F,grub,2.04,u\n";
    let mut sector = [0u8; 512];
    sector[510] = 0x55;
    sector[511] = 0xAA;
    let name = "entry+3-1.conf";
    for n in 0..=entry.len() {
        let _ = bootkit::bls::Entry::parse(&entry[..n]).map(|e| e.images());
    }
    for n in 0..=sbat_text.len() {
        let _ = bootkit::sbat::parse(&sbat_text[..n]);
    }
    for n in 0..=sector.len() {
        let r = bootkit::mbr::boot_code(&sector[..n]);
        assert_eq!(r.is_ok(), n >= 512, "only a full sector is accepted");
    }
    for n in 0..=name.len() {
        let _ = bootkit::bls::parse_boot_count(&name[..n]);
    }
}

#[test]
#[ignore = "boot.hostile.alloc: not built; see ROADMAP.md"]
fn hostile_alloc() {}
