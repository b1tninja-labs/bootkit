//! Stubs for ROADMAP.md rows. Each stays `#[ignore]` with its row id until the row is built; never delete one.

use bootkit::grub::{self, EntryKind};
#[test]
#[ignore = "grub.cfg.lex: not built; see ROADMAP.md"]
fn grub_cfg_lex() {}

#[test]
fn grub_cfg_entries() {
    let cfg = b"set default=0
set timeout=\"5\"
# comment
menuentry 'Example GNU/Linux' --class gnu-linux --id example-gnu-linux {
	linux /vmlinuz root=/dev/sda1 quiet
	initrd /initrd.img
}
submenu \"Advanced\" --id=adv {
  menuentry \"Old \\\" kernel\" {
    if true; then
      linux /old
    fi
  }
}
menuentry Windows
{
  chainloader +1
}
";
    let c = grub::scan(cfg).unwrap();
    assert_eq!(c.settings.len(), 2);
    assert_eq!(
        (c.settings[0].name.as_str(), c.settings[0].value.as_str()),
        ("default", "0")
    );
    assert_eq!(c.settings[1].value, "5", "double quotes are removed");
    assert_eq!(c.entries.len(), 4);
    let e = &c.entries[0];
    assert_eq!(e.kind, EntryKind::Menuentry);
    assert_eq!(e.title, "Example GNU/Linux");
    assert_eq!(e.id.as_deref(), Some("example-gnu-linux"));
    assert_eq!(e.classes, ["gnu-linux"]);
    assert_eq!(e.commands.len(), 2);
    assert_eq!(e.commands[0].name, "linux");
    assert_eq!(e.commands[0].args, ["/vmlinuz", "root=/dev/sda1", "quiet"]);
    let sub = &c.entries[1];
    assert_eq!(
        (sub.kind, sub.title.as_str(), sub.id.as_deref()),
        (EntryKind::Submenu, "Advanced", Some("adv"))
    );
    assert_eq!(sub.submenu_depth, 0);
    assert_eq!(sub.commands.len(), 0);
    let inner = &c.entries[2];
    assert_eq!(
        inner.title, "Old \" kernel",
        "an escaped quote inside double quotes"
    );
    assert_eq!(inner.submenu_depth, 1);
    assert_eq!(
        inner
            .commands
            .iter()
            .map(|x| x.name.as_str())
            .collect::<Vec<_>>(),
        ["if", "linux", "fi"]
    );
    let win = &c.entries[3];
    assert_eq!(win.title, "Windows");
    assert_eq!(
        win.commands.len(),
        1,
        "a brace on the next line still opens the block"
    );
    assert_eq!(win.commands[0].name, "chainloader");
    // a command after the block is not attributed to the entry, and a stray brace is harmless
    let c = grub::scan(
        b"menuentry a {
}
linux /x
}
}
",
    )
    .unwrap();
    assert_eq!(c.entries[0].commands.len(), 0);
    assert_eq!(grub::scan(&[0xFF]), Err(grub::GrubError::NotUtf8));
}

#[test]
#[ignore = "grub.env: not built; see ROADMAP.md"]
fn grub_env() {}
