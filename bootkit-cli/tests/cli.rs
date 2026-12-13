//! End-to-end tests of the `bootkit-cli` binary. Inputs are built in memory and written to a
//! per-test temporary directory that is removed afterwards; nothing is read from outside it.

use std::path::PathBuf;
use std::process::{Command, Output};

struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("bootkit-cli-test-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Tmp(dir)
    }
    fn file(&self, name: &str, data: &[u8]) -> String {
        let p = self.0.join(name);
        std::fs::write(&p, data).unwrap();
        p.to_str().unwrap().to_string()
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bootkit-cli"))
        .args(args)
        .output()
        .unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn entry_json_and_boot_counting_from_the_file_name() {
    let tmp = Tmp::new("entry");
    let p = tmp.file(
        "os-6.1+2-1.conf",
        b"title Example \"OS\"\nlinux /vmlinuz\nuki /u.efi\nmystery 1\n",
    );
    let o = run(&["entry", &p]);
    assert_eq!(o.status.code(), Some(0));
    let s = out(&o);
    assert!(s.starts_with("{\"ok\":true,\"kind\":\"entry\""), "{s}");
    assert!(s.contains("\"title\":\"Example \\\"OS\\\"\""), "{s}");
    assert!(
        s.contains("{\"kind\":\"Linux\",\"value\":\"/vmlinuz\"}"),
        "{s}"
    );
    assert!(s.contains("{\"kind\":\"Uki\",\"value\":\"/u.efi\"}"), "{s}");
    assert!(
        s.contains("\"boot_counting\":{\"tries_left\":2,\"tries_done\":1,\"bad\":false}"),
        "{s}"
    );
    assert!(s.contains("\"unknown_keys\":[\"mystery\"]"), "{s}");
    let t2 = run(&["entry", "--text", &p]);
    assert!(out(&t2).contains("names Linux: /vmlinuz (not read; see vmlinuxkit)"));
}

#[test]
fn sector_sbat_loader_grub() {
    let tmp = Tmp::new("others");
    let mut sec = vec![0u8; 512];
    sec[..3].copy_from_slice(&[0xEB, 0x3C, 0x90]);
    sec[3..11].copy_from_slice(b"NTFS    ");
    sec[510] = 0x55;
    sec[511] = 0xAA;
    let s = out(&run(&["sector", &tmp.file("s.bin", &sec)]));
    assert!(
        s.contains("\"signature_ok\":true") && s.contains("\"ntfs_oem\":true"),
        "{s}"
    );
    assert!(s.contains("\"jump\":\"ShortWithNop\""), "{s}");

    let s = out(&run(&[
        "sbat",
        &tmp.file("sbat.csv", b"sbat,1\ngrub,2,Vendor,pkg,1.0,http://x\n"),
    ]));
    assert!(s.contains("\"component\":\"grub\",\"generation\":2"), "{s}");

    let s = out(&run(&[
        "loader",
        &tmp.file("loader.conf", b"timeout 3\nweird x\n"),
    ]));
    assert!(
        s.contains("{\"name\":\"timeout\",\"value\":\"3\",\"known\":true}"),
        "{s}"
    );
    assert!(s.contains("\"known\":false"), "{s}");

    let s = out(&run(&[
        "grub",
        &tmp.file("grub.cfg", b"menuentry 'A' {\n  linux /k\n}\n"),
    ]));
    assert!(
        s.contains("\"text_scan_only\":true") && s.contains("\"title\":\"A\""),
        "{s}"
    );
}

#[test]
fn sector_reads_only_the_first_4096_bytes() {
    let tmp = Tmp::new("sector-big");
    let mut big = vec![0u8; 3_000_000];
    big[510] = 0x55;
    big[511] = 0xAA;
    let o = run(&["sector", &tmp.file("big.img", &big)]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "a large image is not a limit error for `sector`"
    );
}

#[test]
fn bcd_is_reported_unsupported() {
    let tmp = Tmp::new("bcd");
    let o = run(&["bcd", &tmp.file("BCD", b"regf")]);
    assert_eq!(o.status.code(), Some(5));
    assert!(out(&o).contains("\"kind\":\"unsupported\""));
}

#[test]
fn limits_usage_and_special_files() {
    let tmp = Tmp::new("errors");
    let p = tmp.file("e.conf", &vec![b'a'; 2000]);
    let o = run(&["entry", "--max-bytes", "1000", &p]);
    assert_eq!(o.status.code(), Some(3));
    assert!(out(&o).contains("\"kind\":\"limit\""));
    assert_eq!(
        run(&["entry", "--max-bytes", "0", &p]).status.code(),
        Some(4)
    );
    assert_eq!(
        run(&["entry", "--max-bytes", "99999999999", &p])
            .status
            .code(),
        Some(4)
    );
    assert_eq!(run(&["frobnicate", &p]).status.code(), Some(4));
    assert_eq!(run(&["entry"]).status.code(), Some(4));
    assert_eq!(run(&["entry", "--bogus", &p]).status.code(), Some(4));
    let dir = tmp.0.to_str().unwrap();
    assert_eq!(
        run(&["entry", dir]).status.code(),
        Some(4),
        "a directory is not a file"
    );
    assert_eq!(
        run(&["entry", &format!("{dir}/missing")]).status.code(),
        Some(4)
    );
    assert_eq!(
        run(&["sector", &tmp.file("short", &[0u8; 511])])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn hostile_input_never_crashes_and_output_is_bounded() {
    let tmp = Tmp::new("hostile");
    // Deterministic pseudo-random bytes (xorshift), plus control characters and unbalanced braces.
    let mut state = 0x1234_5678_9abc_def0_u64;
    let mut noise = Vec::new();
    for _ in 0..60_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        noise.push(state.to_le_bytes()[0]);
    }
    let nasty: Vec<u8> =
        b"menuentry '\x01\x02 {{{ } }} \\\"\n\n\"unterminated\nset a=\n,\n,,,,\n".repeat(500);
    for (i, data) in [noise, nasty].iter().enumerate() {
        let p = tmp.file(&format!("in{i}"), data);
        for cmd in ["sector", "entry", "sbat", "loader", "grub", "eltorito"] {
            let o = run(&[cmd, &p]);
            let code = o.status.code().unwrap();
            assert!(matches!(code, 0 | 2), "{cmd} on input {i}: exit {code}");
            assert!(
                o.stdout.len() <= data.len() * 6 + 4096,
                "{cmd}: output {} bytes",
                o.stdout.len()
            );
            let s = out(&o);
            assert!(
                s.starts_with('{') && s.ends_with("}\n"),
                "{cmd}: one JSON line"
            );
            assert_eq!(
                s.matches('\n').count(),
                1,
                "{cmd}: control characters are escaped"
            );
        }
    }
}

#[test]
fn eltorito_reads_the_boot_record_and_catalog_from_an_image() {
    let tmp = Tmp::new("eltorito");
    let mut img = vec![0u8; 20 * 2048];
    let rec = 17 * 2048;
    img[rec + 1..rec + 6].copy_from_slice(b"CD001");
    img[rec + 6] = 1;
    img[rec + 7..rec + 30].copy_from_slice(b"EL TORITO SPECIFICATION");
    img[rec + 0x47..rec + 0x4B].copy_from_slice(&19u32.to_le_bytes());
    let cat = 19 * 2048;
    img[cat] = 1;
    img[cat + 4..cat + 11].copy_from_slice(b"ACME CD");
    img[cat + 0x1E] = 0x55;
    img[cat + 0x1F] = 0xAA;
    let sum = img[cat..cat + 32].chunks_exact(2).fold(0u16, |a, w| {
        a.wrapping_add(u16::from_le_bytes([w[0], w[1]]))
    });
    img[cat + 0x1C..cat + 0x1E].copy_from_slice(&0u16.wrapping_sub(sum).to_le_bytes());
    img[cat + 32] = 0x88;
    img[cat + 38..cat + 40].copy_from_slice(&4u16.to_le_bytes());
    img[cat + 40..cat + 44].copy_from_slice(&21u32.to_le_bytes());
    // a final section header with one entry: ATAPI and SCSI bits, criteria type 1 and its bytes
    img[cat + 64] = 0x91;
    img[cat + 66] = 1;
    img[cat + 96] = 0x88;
    img[cat + 97] = 0xC0;
    img[cat + 108] = 1;
    img[cat + 109] = 0xAB;
    img[cat + 127] = 0xCD;
    let o = run(&["eltorito", &tmp.file("a.iso", &img)]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    let s = out(&o);
    assert!(s.contains("\"catalog_sector\":19"), "{s}");
    assert!(
        s.contains("\"type\":\"boot\",\"bootable\":true,\"media_type\":0"),
        "{s}"
    );
    assert!(s.contains("\"sector_count\":4,\"load_rba\":21"), "{s}");
    let criteria = format!("ab{}cd", "00".repeat(17));
    assert!(
        s.contains("\"section_entry\":false,\"continuation\":false,\"atapi_driver\":false,\"scsi_driver\":false,\"selection_criteria_type\":null,\"selection_criteria_hex\":null}"),
        "{s}"
    );
    assert!(
        s.contains(&format!(
            "\"section_entry\":true,\"continuation\":false,\"atapi_driver\":true,\"scsi_driver\":true,\"selection_criteria_type\":1,\"selection_criteria_hex\":\"{criteria}\"}}"
        )),
        "{s}"
    );
    let t = out(&run(&["eltorito", "--text", &tmp.file("t.iso", &img)]));
    assert!(
        t.contains(&format!(
            "ATAPI driver: yes, SCSI drivers: yes, selection criteria type 1: {criteria}"
        )),
        "{t}"
    );
    assert_eq!(t.matches("ATAPI driver").count(), 1, "{t}");
    // an image without a boot record, a short image, and a catalog pointer past the end are invalid
    assert_eq!(
        run(&["eltorito", &tmp.file("plain.iso", &vec![0u8; 40_000])])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        run(&["eltorito", &tmp.file("short.iso", &[0u8; 100])])
            .status
            .code(),
        Some(2)
    );
    let mut far = img.clone();
    far[rec + 0x47..rec + 0x4B].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        run(&["eltorito", &tmp.file("far.iso", &far)]).status.code(),
        Some(2)
    );
}

#[test]
fn grub_text_view_does_not_grow_with_the_square_of_the_nesting() {
    let tmp = Tmp::new("nesting");
    let input = "submenu s {\nx\n".repeat(2000);
    let o = run(&["grub", "--text", &tmp.file("grub.cfg", input.as_bytes())]);
    assert_eq!(o.status.code(), Some(0));
    assert!(
        o.stdout.len() < 10 * input.len(),
        "{} bytes from {}",
        o.stdout.len(),
        input.len()
    );
}
