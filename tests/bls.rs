//! Built rows have tests; the others are stubs that stay `#[ignore]` with their row id until built, never deleted.

use bootkit::bls::{BlsError, Entry, ImageKind, parse_boot_count};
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
#[ignore = "bls.paths: not built; see ROADMAP.md"]
fn bls_paths() {}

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
#[ignore = "bls.type2: not built; see ROADMAP.md"]
fn bls_type2() {}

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
#[ignore = "loader.vars.names: not built; see ROADMAP.md"]
fn loader_vars_names() {}

#[test]
#[ignore = "loaderconf.values: not built; see ROADMAP.md"]
fn loaderconf_values() {}
