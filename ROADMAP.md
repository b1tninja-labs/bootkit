# bootkit roadmap: the obligation matrix and the open decisions

Written 2026-12-05. `bootkit` is a Rust library crate: a read-only, sans-I/O examiner of boot artifacts. `PLAN.md` holds
the scope and boundaries; `docs/sources.md` holds every source with its status. Rows are `Status | Obligation | Anchor | Test`,
the grammar `projecthub sync` reads for Rust projects; the row id leads the Obligation cell and the milestone closes it.

Status:

- `[open]` not built; every named test is an `#[ignore]` stub under `tests/` whose reason names the row id, never
  deleted, filled in when the row is built.
- `[ok]` the named tests exist, passed, and each was shown to fail when the behaviour it checks was broken once.
  Rows built on 2026-12-05 (the MVP slice and its command line, see `README.md`): `eltorito.record`, `eltorito.validation`, `eltorito.entry`, `eltorito.section`, `eltorito.hostile`, `cli.eltorito`, `bls.type1.parse`, `bls.type1.names-image`, `bls.counting`, `bls.paths`, `bls.type2`, `sbat.csv`, `loaderconf.parse`, `loaderconf.values`, `grub.cfg.entries`, `mbr.code.region`, `mbr.code.empty`, `mbr.code.digest`, `sector.facts`, `cli.commands`, `cli.bounds`, `boot.hostile.truncate`, `boot.hostile.noio`. `boot.hostile.alloc` remains open.

Scope change 2026-12-05 (owner): Linux kernel images, including unified kernel images, belong to `vmlinuxkit`. A boot entry
that names one is recorded as naming it; there are no UKI or kernel rows here.

Anchors cite sources as listed in `docs/sources.md`. Anchors marked "web-read" were read through a summarising fetch
tool and must be re-read raw (`src.recheck`) before the row is built. No layout, number or GUID in a row comes from
memory.

## Milestones

| Milestone | Ends with | Rows |
|---|---|---|
| M0 | Sources found and listed; this matrix; web sources re-read raw | `src.recheck` |
| M1 | Text-only rows and the command line: boot entries, SBAT text, MBR code region, Windows file names, hostile baseline | `bls.type1.*`, `bls.paths`, `bls.counting`, `sbat.csv`, `mbr.code.region`, `mbr.code.empty`, `mbr.code.digest`, `win.paths`, `boot.hostile.*` |
| M2 | Rows that lean on a neighbour's accessor | `bls.sort`, `bls.type2`, `loaderconf.parse`, `sbat.section`, `vbr.fat.code`, `vbr.ntfs.code`, `win.bootmgr.identify` |
| M3 | El Torito; boot-loader variable names; SbatLevel | `eltorito.*`, `loaderconf.values`, `loader.vars.names`, `sbat.level` |
| M4 | GRUB text; BCD hive and elements | `grub.cfg.*`, `sbat.grub`, `win.bcd.hive`, `win.bcd.objects`, `win.bcd.elements` |
| M5 | Rows blocked on owner input or a missing source | `mbr.code.known`, `mbr.hybrid`, `vbr.exfat.code`, `grub.env`, `win.bcd.devices`, `win.bcd.real` |

## Obligations

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [open] | `src.recheck`: re-fetch every web-read source raw (the notes in `docs/sources.md` came through a summarising fetch tool) and record sha256, date and the exact key names before any row below is built; **done 2026-12-05 for the Boot Loader Specification and shim `SBAT.md` only** (hashes in `docs/sources.md`); the rest remain (M0) | `docs/sources.md` "Web-read only" | `tests/spec.rs::src_recheck` (stub) |
| [ok] | `mbr.code.region`: the MBR boot-code region is the 440 bytes before the disk signature, taken as a borrowed slice of a sector whose length and 0xAA55 signature are checked here (the records are `diskkit`'s and are not read, and bootkit has no dependency on it); the 424 in UEFI Table 5.1 is a typo against Table 5.3 and the C struct (M1) | UEFI 2.11 5.2.1 Table 5.1 and 5.3; `diskkit` rows `mbr.sector`, `mbr.validate` | `tests/mbr.rs::mbr_code_region` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `mbr.code.empty`: report whether the region is all zero, and the first and last non-zero offset; no claim about what the code does (M1) | UEFI 2.11 5.2.1 (code "shall not be executed on UEFI systems"; content unspecified) | `tests/mbr.rs::mbr_code_empty` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `mbr.code.digest`: a caller-supplied hash function digests the region; the crate holds no hash implementation and no dependency (M1) | `PLAN.md` boundaries; no primary source states a digest for boot code | `tests/mbr.rs::mbr_code_digest` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `mbr.code.known`: identify boot code by a table of documented byte patterns, each entry carrying its own source; **blocked on owner decision D3** (no primary source says what any boot code contains) (M5) | owner decision D3; `docs/sources.md` "What a primary source can say" | `tests/mbr.rs::mbr_code_known` (stub) |
| [open] | `mbr.hybrid`: a protective MBR that also carries real records (hybrid MBR) and an isohybrid image are reported as such; records via `diskkit`, never re-parsed (M5) | UEFI 2.11 5.2.3; `diskkit` ROADMAP (hybrid MBR open there); no source for isohybrid | `tests/mbr.rs::mbr_hybrid` (stub) |
| [open] | `vbr.fat.code`: the FAT volume boot code extent: the bytes after the BPB up to byte 510, offsets taken from `fatkit` (FAT12/16 against FAT32), jump form EB ?? 90 or E9 ?? ?? reported, FAT32 additional boot sectors left to `fatkit` (M2) | fatgen103 v1.03 (`fatkit` S2, S8); not in the corpus | `tests/vbr.rs::vbr_fat_code` (stub) |
| [open] | `vbr.ntfs.code`: the NTFS boot-sector code extent after the BPB, offsets from `ntfskit`; **layout is secondary-sourced only** (MS-FSCC 5.3 names `$Boot` and gives no layout) (M2) | `ntfskit` `ntfs.boot.bpb`; MS-FSCC 5.3 (name only) | `tests/vbr.rs::vbr_ntfs_code` (stub) |
| [open] | `vbr.exfat.code`: exFAT main boot sector BootCode at offset 120, 390 bytes, BootSignature 0xAA55 at 510, main region sectors 0 to 11 and backup 12 to 23; **blocked on the exFAT specification being read in full** (web-read to 100,000 of about 159,700 characters only) and on `exfatkit` existing (M5) | exFAT specification (Learn), 3.1.19, 3.1.20, region layout | `tests/vbr.rs::vbr_exfat_code` (stub) |
| [ok] | `eltorito.record`: the El Torito boot record volume descriptor (type 0, `CD001`, version 1, boot system identifier `EL TORITO SPECIFICATION`, catalog sector pointer), found through the volume descriptors `iso9660` already walks, never by re-reading ECMA-119 structures (M3) | El Torito 1.0 Fig. 7 (web-read); ECMA-119 9.2; `iso9660` leaves boot records unread | `tests/eltorito.rs::eltorito_record` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `eltorito.validation`: validation entry: header id, platform id, id string, checksum words sum to zero, key bytes 0x55 and 0xAA; a failed sum is reported, not repaired (M3) | El Torito 1.0 Fig. 2 (web-read) | `tests/eltorito.rs::eltorito_validation` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `eltorito.entry`: initial/default and section entries: boot indicator 0x88 bootable or 0x00 not, media type 0 to 4, load segment, system type, sector count, load RBA; no-emulation image extent reported, never loaded (M3) | El Torito 1.0 section 2 and Fig. 3 to 6 (web-read) | `tests/eltorito.rs::eltorito_entry` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `eltorito.section`: section headers and extension entries chain; header and entry chaining: a header's entry count says how many following boot entries are Section Entries, an extension record follows a Section Entry whose bit 5 is set; the parser follows the structure (default entry, headers with their counted entries and extensions, final header `0x91`) and stops there, because three real ISOs put unrelated data right after the last entry; **the extension layout is read from a figure whose byte labels are shifted in the text and no real image had one (unverified)**; little-endian fields and 32-byte entries were confirmed on the real images, and platform id 0xEF marking an EFI image is `efikit`'s (M3) | El Torito 1.0; UEFI 2.11 13.3.2.1 | `tests/eltorito.rs::eltorito_section` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `eltorito.hostile`: a catalog pointer past the volume, a catalog that loops through section headers, and a Fig. 7 offset typo (47-4A overlapping 4A-7FF as printed) all end in an error or a stated reading, never a panic or unbounded loop (M3) | El Torito 1.0 Fig. 7; hostile-input stance in `PLAN.md` | `tests/eltorito.rs::eltorito_hostile` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `bls.type1.parse`: a Type #1 entry (`*.conf`): one `key value` per line, comments, repeated keys; the keys title, version, machine-id, sort-key, linux, initrd, efi, uki, uki-url, options, devicetree, devicetree-overlay, architecture, profile, extra are named and anything else is kept as unknown (M1) | Boot Loader Specification 4.1, 4.1.1 (web-read); **text only** | `tests/bls.rs::bls_type1_parse` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `bls.type1.names-image`: an entry that names a kernel (`linux`), a UKI (`uki`, `uki-url`) or an EFI program (`efi`) is reported as naming one, with the path as written; the image is **not** read: a pointer to `vmlinuxkit` (M1) | Boot Loader Specification 4.1.1; scope change 2026-12-05 (`PLAN.md`) | `tests/bls.rs::bls_type1_names_image` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `bls.paths`: locations and markers as constants (`/loader/entries/`, `/loader/entries.srel` with content `type1`, `/EFI/Linux/`, the ESP and XBOOTLDR GPT type GUIDs as printed text, MBR type 0xEA) and the entry file-name rule (ends `.conf`, no leading dot, ASCII letters, digits and `+ - _ .`, at most 255 bytes); GUID bytes stay `diskkit`'s (M1) | Boot Loader Specification, partitions and Type #1 sections (raw, read 2026-12-05) | `tests/bls.rs::bls_paths` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `bls.counting`: boot counting in a file name: `+tries-left` or `+tries-left-tries-done` before the `.conf` or `.efi` suffix; parse and render, never rename (M1) | Boot Loader Specification, Boot Counting (web-read) | `tests/bls.rs::bls_counting` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `bls.sort`: the sort order (bad entries last; sort-key, machine-id, then version descending; then file name with the suffix removed, descending version sort; ties among bad entries by tries done); **blocked: the version comparison is the separate UAPI.10 Version Format Specification, which has not been read** (M2) | Boot Loader Specification, Sorting (web-read) | `tests/bls.rs::bls_sort` (stub) |
| [ok] | `bls.type2`: a Type #2 entry is a file under `/EFI/Linux/` ending `.efi`; this crate checks the file name and reads its boot-counting suffix and points at `vmlinuxkit` for the image (M2) | Boot Loader Specification 4.4; scope change 2026-12-05 | `tests/bls.rs::bls_type2` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `loaderconf.parse`: `loader.conf` lines (UTF-8, empty and `#` lines ignored, option name, whitespace, value as written) with the 14 option names the manual lists flagged known; **value grammars are not interpreted** (`loaderconf.values`) (M2) | systemd `loader.conf(5)` (raw man XML, read 2026-12-05) | `tests/bls.rs::loaderconf_parse` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `loader.vars.names`: names of the boot-loader interface variables under GUID 4a67b082-0a4c-41cf-b6c7-440b29bb8c4f (LoaderEntryDefault, LoaderEntrySelected, LoaderInfo, ...) so a caller holding `efikit` variables can label them; the values are `efikit`'s (M3) | systemd BOOT_LOADER_INTERFACE.md, `systemd-boot(7)`, `systemd-stub(7)` (web-read) | `tests/bls.rs::loader_vars_names` (stub) |
| [ok] | `sbat.csv`: parse the text of an `.sbat` section or an SbatLevel payload: first line `sbat,1,SBAT Version,sbat,1,<URL>`, then component_name, component_generation, then optional vendor_name, vendor_package_name, vendor_version, vendor_url; generations are decimal; unknown extra columns kept (M1) | shim `SBAT.md` (web-read; the file is at the repository root, not `docs/sbat.md`) | `tests/sbat.rs::sbat_csv` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `sbat.section`: locate the `.sbat` section of a PE image through `pekit`'s section table and hand its raw range to `sbat.csv`; **needs a section-by-name helper that `pekit` lacks** (D2) (M2) | shim `SBAT.md` "How to add .sbat sections"; `pekit` rows `sect.table`, `sect.raw-bounds` | `tests/sbat.rs::sbat_section` (stub) |
| [open] | `sbat.level`: the SbatLevel and its policy payload (previous/latest/automatic): parsed and described; comparing a component generation against a level is `sbkit`'s, which judges (M3) | shim `SBAT.md` "UEFI SBAT Variable content"; `sbkit` PLAN; owner decision D1 | `tests/sbat.rs::sbat_level` (stub) |
| [open] | `sbat.grub`: GRUB's own SBAT metadata and the shim-lock interaction are described only as GRUB documents them (M4) | GRUB manual 19.4, 19.5 (web-read, first 100,000 of about 590,000 characters) | `tests/sbat.rs::sbat_grub` (stub) |
| [open] | `grub.cfg.lex`: tokenise `grub.cfg` as text: words, quoting, comments, `{ }` blocks; **blocked: the GRUB manual has no formal grammar** (prose in chapters 6 and 17), so the grammar is a decision (D4) and not a row until the manual's sections are read in full (M4) | GRUB manual 6, 17 (web-read, partial) | `tests/grub.rs::grub_cfg_lex` (stub) |
| [ok] | `grub.cfg.entries`: a **text scan** of `menuentry` and `submenu` blocks (title, `--id`, `--class`, nesting depth, the commands inside as words with the three GRUB quoting forms removed) and top-level `set name=value` lines; nothing is evaluated, expanded or run, and quotes do not span lines (M4) | GRUB manual 17.1.1, 17.1.2 and the quoting section (raw, read 2026-12-05) | `tests/grub.rs::grub_cfg_entries` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `grub.env`: the `grubenv` block (saved_entry, next_entry) as GRUB documents it; **block layout not located in any source read** (M5) | GRUB manual 15.3 (web-read, not reached) | `tests/grub.rs::grub_env` (stub) |
| [open] | `win.paths`: the Windows boot file names on an ESP: `\EFI\Microsoft\Boot\bootmgfw.efi`, `\EFI\Microsoft\Boot\BCD`, `winload.efi`, `memtest.efi`; lookups case-insensitive (the real image stores `Boot` as a long name and `BOOTX64.EFI` as 8.3); constants are Microsoft facts `efikit` declined to hold (M1) | Microsoft Learn "BCD system store settings for UEFI" (web-read); `efikit`/`pekit` real-image checks | `tests/win.rs::win_paths` (stub) |
| [open] | `win.bootmgr.identify`: a PE image is described as a Windows boot application: subsystem 16 (`pekit` P11), machine, and the `bootmgfw.efi` against `BOOTX64.EFI` identity left to a caller-supplied hash; trust is `sbkit` (M2) | `pekit` `efi.real-image`, P11; PE Format (Learn) | `tests/win.rs::win_bootmgr_identify` (stub) |
| [open] | `win.bcd.hive`: open a BCD store: a `regf` hive (`\EFI\Microsoft\Boot\BCD`, 20,480 bytes on the real image); **blocked on a Rust hive reader with key and value enumeration, which does not exist** (`winhive` is Python and reads one value; D2) (M4) | `winhive` `regf.*`; Suhanov unofficial format note; no Microsoft specification | `tests/win.rs::win_bcd_hive` (stub) |
| [open] | `win.bcd.objects`: the object keys (`Objects\{GUID}`), object type (`Description\Type`) and well-known object GUIDs ({bootmgr}, {default}, {current}, {memdiag}); **the key layout is not in any Microsoft document read**, so this row is reverse-engineered or owner-supplied until a source is found (M4) | Microsoft Learn BCD pages name objects only; archived WMI BCD object-type pages (not fetched) | `tests/win.rs::win_bcd_objects` (stub) |
| [open] | `win.bcd.elements`: element identifiers (for example OSDevice 0x21000001, SystemRoot 0x22000002, NxPolicy 0x25000020 as the archived WMI page prints them) and their format classes; **blocked on importing the archived `bcd*elementtypes` pages**, of which only `bcdosloaderelementtypes` was read (M4) | archived WMI BCD provider pages (Learn, previous-versions); `bcdedit /set` page | `tests/win.rs::win_bcd_elements` (stub) |
| [open] | `win.bcd.devices`: device elements (partition, ramdisk, boot device) decoded; **no source read states the binary layout** (`bcddeviceelement` page not fetched) (M5) | archived WMI `bcddeviceelement` (not fetched) | `tests/win.rs::win_bcd_devices` (stub) |
| [open] | `win.bcd.real`: a real BCD from a Windows ESP opens and its default loader is reported; **blocked on a supplied store** (the 20,480-byte store on the Windows Server 2025 evaluation VHDX is the obvious candidate) (M5) | owner-supplied image | `tests/win.rs::win_bcd_real` (stub) |
| [ok] | `boot.hostile.noio`: `tests/lint.rs` greps `src/` for file, network, clock and randomness APIs and for `unsafe`; the crate is sans-I/O and never boots, emulates or runs anything (M1) | `AGENTS.md` invariants | `tests/hostile.rs::hostile_noio` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `boot.hostile.truncate`: every parser given every prefix of a valid input returns an error or a shorter reading, never a panic (M1) | hostile-input stance, `PLAN.md` | `tests/hostile.rs::hostile_truncate` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `boot.hostile.alloc`: no count, length or offset read from input sizes an allocation or a loop before it is checked against the input length and a cap (M1) | hostile-input stance, `PLAN.md` | `tests/hostile.rs::hostile_alloc` (stub) |
| [ok] | `loaderconf.values`: value grammars per option (booleans yes/y/true/t/on/1 and no/n/false/f/off/0, `timeout` words, `console-mode` values, `default` globs) as `loader.conf(5)` states them (M3) | systemd `loader.conf(5)` (raw, read 2026-12-05) | `tests/bls.rs::loaderconf_values` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `sector.facts`: for a sector of 512 bytes or more, the signature at 510, the FAT jump form at 0 (`EB ?? 90`, `E9 ?? ??`), the eight bytes at 3 and whether they are `NTFS` and four spaces, the four bytes at 440, and the extent of non-zero code in the first 440 bytes; no BPB field, no record, no interpretation of the code (M1) | UEFI 2.11 5.2.1 Table 5.1; fatgen103 v1.03 (`BS_jmpBoot`, `BS_OEMName`; text extract); `ntfskit` `ntfs.boot.bpb` (secondary) | `tests/sector.rs::sector_facts` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `cli.commands`: `bootkit-cli sector\|entry\|sbat\|loader\|grub <path>` prints one JSON line (`--text` for a human view); read-only, one file, no network; std-only separate crate, hand-rolled argument parsing, no dependency (M1) | `README.md` "Command line"; libraries rows `sector.facts`, `bls.*`, `sbat.csv`, `loaderconf.parse`, `grub.cfg.entries` | `bootkit-cli/tests/cli.rs::entry_json_and_boot_counting_from_the_file_name`, `sector_sbat_loader_grub` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `cli.bounds`: at most `--max-bytes` (default 1 MiB, at most 16 MiB) read, `limit` exit 3 beyond it, `sector` reads at most 4096 bytes, a directory or missing file is `io`, output at most six times the input, a panic is reported as `invalid`; random and unbalanced input never crashes (M1) | hostile-input stance, `PLAN.md` | `bootkit-cli/tests/cli.rs::limits_usage_and_special_files`, `sector_reads_only_the_first_4096_bytes`, `hostile_input_never_crashes_and_output_is_bounded` (each shown to fail under a one-line mutation, 2026-12-05) |
| [ok] | `cli.eltorito`: `bootkit-cli eltorito <image>` reads the boot record at sector 17 (2048-byte sectors assumed) and at most 4096 bytes of the boot catalog it points at, nothing else, and prints the entries; an image with no boot record, a short image and a pointer past the end are `invalid` (M3) | El Torito 1.0 section 2; `eltorito.*` | `bootkit-cli/tests/cli.rs::eltorito_reads_the_boot_record_and_catalog_from_an_image` (each shown to fail under a one-line mutation, 2026-12-05) |
| [open] | `cli.bcd`: `bootkit-cli bcd <path>` lists the entries of a BCD store; today it answers `unsupported` with exit 5; **blocked on a hive reader** (D2) and on `win.bcd.*` (M4) | `win.bcd.hive`, `win.bcd.objects`, `win.bcd.elements` | `bootkit-cli/tests/bcd.rs::bcd_lists_entries` (stub); `bcd_is_reported_unsupported` passes today |

## Owner decisions

- **D1, SBAT ownership.** `sbkit`'s PLAN recommends that SBAT evaluation (comparing generations against a level) lives in
  `sbkit`; `bootkit` parses and describes. The shared SBAT CSV type has no owner. Recommended: `bootkit` owns the
  parse (`sbat.csv`, `sbat.level`) and `sbkit` depends on it. Rows `sbat.*` are written that way until answered.
- **D2, hive reader and PE section lookup.** BCD needs a Rust registry-hive reader with key and value enumeration;
  `winhive` is Python and reads one value, `regfwire` is a redirect. Either a new crate or `winhive`'s successor is
  needed before `win.bcd.hive`. Separately `pekit` has no section-by-name lookup; ask for a `pekit` row or accept a
  local name comparison over `SectionTable` (blocks `sbat.section`).
- **D3, boot-code identification.** No primary source says what any boot code contains, so a table of known byte
  patterns is heuristic and secondary. Decide whether to ship one at all (`mbr.code.known`); the default is digests only
  (`mbr.code.digest`).
- **D4, GRUB grammar.** The GRUB manual has no formal grammar. Decide whether `grub.cfg` is tokenised at all, or only
  `menuentry` blocks and `set` lines are recognised.
- **D5, El Torito owner.** `iso9660` leaves boot records unread and nobody owns the catalog. Recommended: `bootkit`,
  reading the volume descriptors through `iso9660`.
- **D6, BCD sources.** Microsoft publishes no hive or element specification; the only element identifiers read are on an
  archived WMI page. Decide whether archived pages plus a real store are an acceptable anchor, or whether the BCD rows
  stay unbuilt.
- **D7, real images.** A real BCD, a real MBR and FAT/NTFS VBRs, a BIOS-bootable ISO and a Linux ESP with entries
  (supplied or taken from the Windows Server 2025 evaluation image already used by `efikit` and `pekit`).

## Command line (`bootkit-cli`)

Plan: a separate std-only crate in this workspace, no dependency, hand-rolled arguments, read-only, one file per
run, one line of JSON on stdout (or `--text`), exit codes 0, 2 invalid, 3 limit, 4 io or usage, 5 unsupported. The
library is `no_std` with `alloc` and does the examining; the binary only reads one bounded file and prints.

| Command | Examines | State |
|---|---|---|
| `sector` | first sector: signature, jump form, OEM bytes, NTFS marker, boot-code extent | built (`sector.facts`) |
| `entry` | Boot Loader Specification Type #1 entry and the boot counting in its file name; names kernels and UKIs, never reads them | built |
| `sbat` | `.sbat` or `SbatLevel` text | built |
| `loader` | systemd-boot `loader.conf` lines | built, values uninterpreted (`loaderconf.values`) |
| `grub` | `grub.cfg` text scan | built, partial by design (D4) |
| `eltorito` | an ISO image's El Torito boot record and catalog (two bounded reads) | built |
| `bcd` | BCD store entries | not built: answers `unsupported`; blocked on D2 |

Left: reading a PE image's `.sbat` section (`sbat.section`, needs D2's `pekit` helper), disk images as input
rather than one extracted file, and the BCD command.
