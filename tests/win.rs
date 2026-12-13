//! Stubs for ROADMAP.md rows. Each stays `#[ignore]` with its row id until the row is built; never delete one.

use bootkit::win::{self, Artifact, Volume};

#[test]
fn win_paths() {
    use Volume::{SystemPartition as Esp, WindowsPartition as Os};
    let expected = [
        (
            Artifact::BootManager,
            Esp,
            r"\EFI\Microsoft\Boot\bootmgfw.efi",
        ),
        (Artifact::BcdStore, Esp, r"\EFI\Microsoft\Boot\BCD"),
        (
            Artifact::MemoryTester,
            Esp,
            r"\EFI\Microsoft\Boot\memtest.efi",
        ),
        (Artifact::OsLoader, Os, r"\Windows\System32\winload.efi"),
    ];
    assert_eq!(win::ARTIFACTS, expected.map(|e| e.0));
    for (artifact, volume, path) in expected {
        assert_eq!((artifact.volume(), artifact.path()), (volume, path));
        for spelled in [
            path.to_owned(),
            path.to_ascii_lowercase(),
            path.to_ascii_uppercase(),
        ] {
            assert_eq!(win::lookup(volume, &spelled), Some(artifact), "{spelled}");
        }
        let elsewhere = if volume == Esp { Os } else { Esp };
        assert_eq!(win::lookup(elsewhere, path), None, "{path}");
    }
    for path in [
        "",
        r"\",
        r"EFI\Microsoft\Boot\BCD",
        "/EFI/Microsoft/Boot/BCD",
        r"S:\EFI\Microsoft\Boot\BCD",
        r"\EFI\Microsoft\Boot\BCD.LOG",
        "\\EFI\\Microsoft\\Boot\\BCD\0",
        r"\EFI\Microsoft\Boot",
        r"\EFI\Boot\BOOTX64.EFI",
        "bootmgfw.efi",
        // not ASCII: U+017F is the long s
        "\\Windows\\\u{17f}ystem32\\winload.efi",
    ] {
        assert_eq!(win::lookup(Esp, path), None, "{path:?}");
        assert_eq!(win::lookup(Os, path), None, "{path:?}");
    }
}

#[test]
#[ignore = "win.bootmgr.identify: not built; see ROADMAP.md"]
fn win_bootmgr_identify() {}

#[test]
#[ignore = "win.bcd.hive: not built; see ROADMAP.md"]
fn win_bcd_hive() {}

#[test]
#[ignore = "win.bcd.objects: not built; see ROADMAP.md"]
fn win_bcd_objects() {}

#[test]
#[ignore = "win.bcd.elements: not built; see ROADMAP.md"]
fn win_bcd_elements() {}

#[test]
#[ignore = "win.bcd.devices: not built; see ROADMAP.md"]
fn win_bcd_devices() {}

#[test]
#[ignore = "win.bcd.real: not built; see ROADMAP.md"]
fn win_bcd_real() {}
