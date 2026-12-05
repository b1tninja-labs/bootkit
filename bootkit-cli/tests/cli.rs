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
        for cmd in ["sector", "entry", "sbat", "loader", "grub"] {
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
