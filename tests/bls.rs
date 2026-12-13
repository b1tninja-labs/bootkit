//! Built rows have tests; the others are stubs that stay `#[ignore]` with their row id until built, never deleted.

use bootkit::bls::{self, BlsError, Entry, ImageKind, parse_boot_count};
use bootkit::loader;

#[test]
fn bls_type1_parse() {
    // The shape of the specification's example entry (comment, key, spaces, value; repeated keys).
    let text = b"# a comment\ntitle        Fedora 19 (Rawhide)\nsort-key     fedora\n\
        machine-id   6a9857a393724b7a981ebb5b8495b9ea\nversion      3.8.0-2.fc19.x86_64\n\
        options      root=UUID=x quiet\noptions      rw\narchitecture x64\n\
        linux        /a/linux\ninitrd       /a/initrd\ninitrd       /a/modules\nvendorkey  v\nflag\n";
    let e = Entry::parse(text).unwrap();
    assert_eq!(e.get("title"), Some("Fedora 19 (Rawhide)"));
    assert_eq!(e.get("version"), Some("3.8.0-2.fc19.x86_64"));
    assert_eq!(
        e.all("initrd").collect::<Vec<_>>(),
        ["/a/initrd", "/a/modules"]
    );
    assert_eq!(
        e.all("options").collect::<Vec<_>>(),
        ["root=UUID=x quiet", "rw"]
    );
    assert_eq!(e.get("# a comment"), None, "comments are not keys");
    let unknown: Vec<_> = e.unknown().collect();
    assert_eq!(unknown, [("vendorkey", "v"), ("flag", "")]);
    assert_eq!(Entry::parse(&[0xFF]), Err(BlsError::NotUtf8));
}

#[test]
fn bls_type1_names_image() {
    let e = Entry::parse(
        b"title t\nlinux /k\nefi /e.efi\nuki /u.efi\nuki-url http://h/x.efi\ninitrd /i\n",
    )
    .unwrap();
    let imgs = e.images();
    let got: Vec<_> = imgs.iter().map(|i| (i.kind, i.value)).collect();
    assert_eq!(
        got,
        [
            (ImageKind::Linux, "/k"),
            (ImageKind::Efi, "/e.efi"),
            (ImageKind::Uki, "/u.efi"),
            (ImageKind::UkiUrl, "http://h/x.efi"),
        ]
    );
    assert_eq!(Entry::parse(b"title only\n").unwrap().images(), []);
}

#[test]
fn bls_paths() {
    assert_eq!(bls::ENTRIES_DIR, "/loader/entries/");
    assert_eq!(bls::ENTRIES_SREL, "/loader/entries.srel");
    assert_eq!(bls::ENTRIES_SREL_CONTENT, "type1");
    assert_eq!(bls::TYPE2_DIR, "/EFI/Linux/");
    assert_eq!(bls::ESP_TYPE_GUID, "c12a7328-f81f-11d2-ba4b-00a0c93ec93b");
    assert_eq!(
        bls::XBOOTLDR_TYPE_GUID,
        "bc13c2ff-59e6-4262-a352-b275fd6f7172"
    );
    assert_eq!(bls::MBR_BOOT_TYPE, 0xEA);
    assert!(bls::is_entry_file_name("6a98-3.8.0-2.fc19.x86_64.conf"));
    assert!(bls::is_entry_file_name("a+3-1.conf"));
    assert!(
        !bls::is_entry_file_name(".hidden.conf"),
        "names starting with a dot are skipped"
    );
    assert!(!bls::is_entry_file_name("a b.conf"));
    assert!(!bls::is_entry_file_name("caf\u{e9}.conf"));
    assert!(!bls::is_entry_file_name("a.efi"));
    assert!(!bls::is_entry_file_name(".conf"));
    assert!(bls::is_entry_file_name(&format!(
        "{}.conf",
        "a".repeat(250)
    )));
    assert!(
        !bls::is_entry_file_name(&format!("{}.conf", "a".repeat(251))),
        "at most 255 bytes"
    );
}

#[test]
fn bls_counting() {
    let c = parse_boot_count("fedora-6.1+3-1.conf").unwrap();
    assert_eq!((c.tries_left, c.tries_done, c.has_tries_done), (3, 1, true));
    assert!(!c.is_bad());
    let c = parse_boot_count("os+0.efi").unwrap();
    assert_eq!(
        (c.tries_left, c.tries_done, c.has_tries_done),
        (0, 0, false)
    );
    assert!(c.is_bad());
    // leading zeros are accepted: +09 is nine tries
    assert_eq!(parse_boot_count("a+09-0004.conf").unwrap().tries_left, 9);
    assert_eq!(parse_boot_count("a+09-0004.conf").unwrap().tries_done, 4);
    // no counter, wrong suffix, no digits, junk after the digits, suffix not immediate
    assert_eq!(parse_boot_count("plain.conf"), None);
    assert_eq!(parse_boot_count("a+3.txt"), None);
    assert_eq!(parse_boot_count("a+.conf"), None);
    assert_eq!(parse_boot_count("a+3x.conf"), None);
    assert_eq!(parse_boot_count("a+3-.conf"), None);
    assert_eq!(parse_boot_count("a+3.1.conf"), None);
    assert_eq!(parse_boot_count("a+99999999999.conf"), None);
}

#[test]
#[ignore = "bls.sort: not built; see ROADMAP.md"]
fn bls_sort() {}

#[test]
fn bls_type2() {
    assert!(bls::is_type2_file_name("fedora-6.1.efi"));
    assert!(bls::is_type2_file_name("fedora-6.1+3.efi"));
    assert!(!bls::is_type2_file_name("fedora.conf"));
    assert!(!bls::is_type2_file_name("x y.efi"));
    assert_eq!(
        bls::parse_boot_count("fedora-6.1+3.efi")
            .unwrap()
            .tries_left,
        3
    );
}

#[test]
fn loaderconf_parse() {
    let text = b"# comment

default  auto-*
timeout	5
console-mode max
bogus x y
beep
";
    let v = loader::parse(text).unwrap();
    let got: Vec<_> = v.iter().map(|o| (o.name, o.value, o.known)).collect();
    assert_eq!(
        got,
        [
            ("default", "auto-*", true),
            ("timeout", "5", true),
            ("console-mode", "max", true),
            ("bogus", "x y", false),
            ("beep", "", true),
        ]
    );
    assert_eq!(loader::parse(&[0xC3]), Err(loader::LoaderError::NotUtf8));
}

#[test]
fn loader_vars_names() {
    let guid = "4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
    assert_eq!(loader::VENDOR_GUID, guid);
    // Every name the sources give (docs/sources.md), typed here independently of the table.
    let names = "BootCountPath BootSecret ConfigConsoleMode ConfigTimeout ConfigTimeoutOneShot \
        DevicePartUUID DeviceURL Entries EntryDefault EntryLastBooted EntryOneShot EntryPreferred \
        EntrySelected EntrySysFail FactoryResetVariables Features FirmwareInfo FirmwareType \
        ImageIdentifier Info KeyboardLayout PcrSMBIOS SysFailReason SystemToken TimeExecUSec \
        TimeInitUSec TimeMenuUSec Tpm2ActivePcrBanks";
    let stub = "DevicePartUUID DeviceURL Features ImageIdentifier Info PcrInitRDConfExts \
        PcrInitRDSysExts PcrKernelImage PcrKernelParameters Profile TofuAddons TofuState";
    let all: Vec<String> = names
        .split_whitespace()
        .map(|n| format!("Loader{n}"))
        .chain(stub.split_whitespace().map(|n| format!("Stub{n}")))
        .collect();
    let table: Vec<&str> = loader::VARIABLES.iter().map(|v| v.name).collect();
    assert_eq!(table, all);
    for name in &all {
        let v = loader::variable(guid, name).unwrap();
        assert_eq!(v.name, name);
        assert!(!v.label.is_empty(), "{name}");
    }
    assert_eq!(
        loader::variable(guid, "LoaderEntrySelected").unwrap().label,
        "boot entry being booted"
    );
    assert_eq!(
        loader::variable(&guid.to_uppercase(), "LoaderInfo").map(|v| v.name),
        Some("LoaderInfo")
    );
    // Another vendor's GUID, another case, a shortened or lengthened name.
    let other = "8cf2644b-4b0b-428f-9387-6d876050dc67";
    assert_eq!(loader::variable(other, "LoaderInfo"), None);
    assert_eq!(loader::variable("", "LoaderInfo"), None);
    for name in [
        "loaderinfo",
        "LoaderInf",
        "LoaderInfoX",
        "LoaderInfo\0",
        "LoaderTimeMenuUsec",
        "",
    ] {
        assert_eq!(loader::variable(guid, name), None, "{name:?}");
    }
    let tofu = loader::variable(guid, "StubTofuRecord-abc").unwrap();
    assert_eq!(tofu.name, loader::STUB_TOFU_RECORD_PREFIX);
    assert_eq!(loader::variable(guid, "StubTofuRecord-"), None);
    assert_eq!(loader::variable(guid, "StubTofuRecord"), None);
    assert_eq!(loader::variable(other, "StubTofuRecord-abc"), None);
}

#[test]
fn loaderconf_values() {
    use loader::Interpreted::{Bool, Invalid, Keyword, Number, Text};
    let one = |name: &'static str, value: &'static str| {
        let text = format!("{name} {value}\n");
        let text: &'static str = Box::leak(text.into_boxed_str());
        let v = loader::parse(text.as_bytes()).unwrap();
        loader::interpret(&v[0])
    };
    for t in ["yes", "y", "true", "t", "on", "1"] {
        assert_eq!(one("editor", t), Bool(true), "{t}");
    }
    for f in ["no", "n", "false", "f", "off", "0"] {
        assert_eq!(one("beep", f), Bool(false), "{f}");
    }
    assert_eq!(one("auto-reboot", "maybe"), Invalid);
    assert_eq!(one("timeout", "5"), Number(5));
    assert_eq!(one("timeout", "menu-force"), Keyword("menu-force"));
    assert_eq!(one("timeout", "soon"), Invalid);
    assert_eq!(one("console-mode", "2"), Number(2));
    assert_eq!(one("console-mode", "3"), Invalid);
    assert_eq!(one("console-mode", "max"), Keyword("max"));
    assert_eq!(one("secure-boot-enroll", "if-safe"), Keyword("if-safe"));
    assert_eq!(one("secure-boot-enroll", "always"), Invalid);
    assert_eq!(
        one("secure-boot-enroll-action", "shutdown"),
        Keyword("shutdown")
    );
    assert_eq!(
        one("secure-boot-enroll-timeout-sec", "hidden"),
        Keyword("hidden")
    );
    assert_eq!(one("secure-boot-enroll-timeout-sec", "15"), Number(15));
    assert_eq!(one("reboot-on-error", "auto"), Keyword("auto"));
    assert_eq!(one("log-level", "warning"), Keyword("warning"));
    assert_eq!(one("log-level", "loud"), Invalid);
    assert_eq!(one("default", "01234567-*"), Text("01234567-*"));
    assert_eq!(one("whatever", "x"), Text("x"));
    assert_eq!(
        one("editor", "YES"),
        Invalid,
        "case is significant: the manual does not say otherwise"
    );
}
