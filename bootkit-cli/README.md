# bootkit-cli

Command-line front end of [`bootkit`](https://github.com/b1tninja-labs/bootkit): it **examines** one boot artifact
and prints one line of JSON (or a human view with `--text`). It never boots, emulates, runs or installs anything,
reads only the one file you name, and uses no network.

```text
bootkit-cli <sector|entry|sbat|loader|grub|grubenv|eltorito|bcd> [--text] [--max-bytes N] <path>
```

Commands: `sector` (first-sector facts), `eltorito` (an ISO image's El Torito boot record and catalog), `entry` (Boot Loader Specification Type #1 entry), `sbat` (`.sbat` or
`SbatLevel` text), `loader` (systemd-boot `loader.conf`), `grub` (a text scan of `grub.cfg`), `grubenv` (a GRUB environment block: variables with exact hex and an escaped text form, free space, where a damaged record stopped the reading; the external block `env_block` names is reported, never opened), `bcd` (not implemented
yet: answers `unsupported`). Input is capped at 1 MiB by default (16 MiB at most). Exit codes: 0 ok, 2 invalid input,
3 over the limit, 4 io or usage, 5 unsupported. See the library's `README.md` and `ROADMAP.md` for the plan.

Published on crates.io as `bootkit-cli` 0.1.0 (`cargo install bootkit-cli`). This page describes the repository:
0.1.0 has no `eltorito` or `grubenv` command; see `CHANGELOG.md` in the repository for what is not released yet.
