# bootkit sources: the specification spine

Written 2026-12-05 (M0). **In primarysource** means a tool of the `primarysource` MCP server serves it, with a ref.
**In D:\reference** means the file is on disk but no MCP tool serves it. **Web-read** means it was fetched from the URL
in this session through a fetch tool that **summarised** the page, so key names below are leads to re-read raw
(`ROADMAP.md` row `src.recheck`), not verified text. **Not found** means searched and absent. Nothing here quotes a
specification, and no row in `ROADMAP.md` takes a layout, number or GUID from memory.

Scope change 2026-12-05: Linux kernel images (UKI, EFI stub, bzImage, arm64 Image, uImage/FIT, vmlinux) are `vmlinuxkit`'s.
The UAPI-group UKI specification, the Linux x86 boot protocol and the kernel EFI stub document are sources that
`vmlinuxkit`'s session covers; they are listed once under "Owned by vmlinuxkit" and not researched here.

## How the catalog was reached

- primarysource tool groups available: rfc, nist, usb, bluetooth, iso, itu, sae, gm, fido, w3c, plus openspecs. **No
  `uefi_*` tools are exposed** in this session although the corpus exists on disk (`D:\reference\uefi`, committed
  locally in the primarysource repository by the efikit session; the MCP server probably needs a restart).
- `iso_docs` lists no ISO 9660, no El Torito and nothing about boot code. `iso_search` for "El Torito" and "master boot
  record" returned no relevant hit.
- `openspecs` search for BCD, boot configuration, bootmgr, bcdedit, winload: only [MS-ERREF] error-code rows mention
  bcdedit or boot sectors. `D:\reference\msdocs` holds 13 documents (PE, Authenticode, ARM, load config); no BCD.

## Documents

### Platform firmware and disk containers (in D:\reference, UEFI 2.11)

| Source | Used for | State |
|---|---|---|
| UEFI 2.11 5.2.1 to 5.2.3 (Legacy MBR, OS types, protective MBR), `D:\reference\uefi\pages\uefi-2.11\05_GUID_Partition_Table_Format.html` | `mbr.code.region`, `mbr.code.empty`, `mbr.hybrid` | In D:\reference, not in primarysource. Table 5.1 gives disk signature at 440, record array at 446, signature 0xAA55 at 510. **Table 5.1 lists BootCode as 424 while the same chapter's C struct says 440 and Table 5.3 says 440**: the text contradicts itself (`diskkit` already holds 440). Boot code is described only as x86 code that selects a partition and loads its first block, "shall not be executed on UEFI systems"; no content is specified |
| UEFI 2.11 3.1 to 3.5 (`03_Boot_Manager.html`) | `win.paths`, `loader.vars.names` context | In D:\reference. Boot#### and load options are `efikit`'s rows; bootkit only cites |
| UEFI 2.11 13.3.2, 13.3.2.1 (`13_Protocols_Media_Access.html`) | `eltorito.section` | In D:\reference. Partition discovery order GPT, ISO-9660, El Torito, legacy MBR; El Torito no-emulation ESP, platform id 0xEF |
| UEFI 2.11 Appendix Q, 10.3.6 | none | BBS device-path node only; cites El Torito 1.0, BBS 1.01 and PnP BIOS 1.0A as external links |
| UEFI CSM | none | **Not found** in UEFI 2.11 (no hit for "Compatibility Support") |
| UEFI 2.11 2.1.1, 32 (images, signing) | context for `win.bootmgr.identify` | In D:\reference; `pekit` and `efikit` already cite it |
| ECMA-119 5th ed., `D:\reference\ecma\119-5.json` | `eltorito.record` | In D:\reference. 7.2.1: system area is sectors 0 to 15, content not specified. 9.2: boot record descriptor, boot system use field not specified. A 6th edition PDF is in `ecma\incoming` |
| ECMA-167 3rd ed. (`ecma\167-3.json`) | none | In D:\reference; its table of contents lists a Boot Descriptor (9.4), body not read. ECMA-168 **not found** |
| fatgen103 v1.03 | `vbr.fat.code` | **Not in the corpus.** Read as a text extract at `D:\temp\claude\final\fatgen103.txt` (outside any repository): jump forms EB ?? 90 or E9 ?? ??, bootstrap code follows the BPB, 0x55 0xAA at bytes 510 and 511. Cited by `fatkit` as S1 to S34 |
| exFAT specification (Learn: win32/fileio/exfat-specification) | `vbr.exfat.code` | **Web-read, partially** (first 100,000 of about 159,700 characters): main boot region sectors 0 to 11, backup 12 to 23, BootCode at offset 120 for 390 bytes, BootSignature 0xAA55 at 510. `exfatkit` does not exist |
| [MS-FSCC] 5.3 | `vbr.ntfs.code` | In openspecs: names `$Boot`, gives no layout. NTFS boot-sector layout is secondary-sourced in `ntfskit` |
| [MS-ERREF] | none | In openspecs: STATUS_BAD_MASTER_BOOT_RECORD, FVE_E_WRONG_BOOTSECTOR: names only |
| El Torito Bootable CD-ROM Format Specification v1.0, 25 Jan 1995 | `eltorito.*` | **Web-read** `https://www.cs.princeton.edu/courses/archive/fall17/cos318/readings/boot-cdrom.pdf` (same file at pdos.csail.mit.edu and flint.cs.yale.edu); text at `D:\temp\claude\bootkit-research\eltorito.txt`. Fig. 7 boot record, Fig. 2 validation entry (key bytes 0x55 0xAA, checksum words sum to zero), boot indicator 0x88, media types 0 to 4. **Fig. 7's offsets 47-4A and 4A-7FF overlap as printed**, a typo. Not in primarysource or D:\reference |
| BIOS Boot Specification 1.01 | none | **Not found** locally; a web copy listed under lkml.indiana.edu returned 404; unread |
| Plug and Play BIOS Specification 1.0A | none | **Not found** locally; irrelevant to boot-code content; unread |
| A standalone MBR or boot-sector specification | `mbr.code.*` | **Not found.** None exists in any collection |

### What a primary source can say about boot code

Sources define the **container**: offsets, signatures, record layouts, and for exFAT the extent of the boot-code field.
No source read specifies the code's instructions, the BIOS interrupt conventions it uses or its load address (the
El Torito "segment usually 7C0" is the only mention). So the crate can report extents, emptiness, jump forms and a
caller-supplied digest; recognising which boot loader a region belongs to is heuristic and secondary, never normative
(`mbr.code.known`, owner decision D3).

### Linux boot loaders (web-read only)

| Source | URL | Used for | State |
|---|---|---|---|
| Boot Loader Specification (UAPI group) | `https://uapi-group.org/specifications/specs/boot_loader_specification/` | `bls.*` | Web-read, about 7,000 to 8,000 words. Headings: partitions, Type #1 entries and keys, directory layout, conformance marker file, Type #2 EFI UKIs, locating entries, boot counting, sorting. Type #1 keys: title, version, machine-id, sort-key, linux, initrd, efi, uki, uki-url, options, devicetree, devicetree-overlay, architecture, profile, extra. Paths `/loader/entries/*.conf`, `/loader/entries.srel`, `/EFI/Linux/*.efi`. Boot counting `+tries-left-tries-done` before the suffix |
| Discoverable Partitions Specification (UAPI group) | `https://uapi-group.org/specifications/specs/discoverable_partitions_specification/` | `bls.paths` (ESP, XBOOTLDR type GUIDs) | Web-read, about 4,000 words. GUIDs are partition-table facts (`diskkit`); only the two the BLS names are used here |
| shim `SBAT.md` | `https://raw.githubusercontent.com/rhboot/shim/main/SBAT.md` | `sbat.*` | Web-read, about 3,300 words. **The file is `SBAT.md` at the repository root; `docs/sbat.md`, as an earlier brief said, does not exist.** Header line `sbat,1,SBAT Version,sbat,1,<URL>`, columns component_name, component_generation, vendor_name, vendor_package_name, vendor_version, vendor_url, the `.sbat` section, the SbatLevel variable |
| systemd `loader.conf(5)`, `systemd-boot(7)`, `systemd-stub(7)`, `bootctl(1)`, `kernel-install(8)` | raw `man/*.xml` under `github.com/systemd/systemd` (main) | `loaderconf.parse`, `loader.vars.names` | Web-read, 1,300 to 8,000 words each. `systemd.boot-entries` does not exist as a page; entries are the Boot Loader Specification. Variable GUID 4a67b082-0a4c-41cf-b6c7-440b29bb8c4f, Loader* and Stub* variable names |
| systemd `docs/BOOT_LOADER_INTERFACE.md` | raw `github.com/systemd/systemd` main | `loader.vars.names` | Web-read, about 2,000 words |
| GRUB manual | `https://www.gnu.org/software/grub/manual/grub/grub.html` | `grub.*`, `sbat.grub` | Web-read, **first 100,000 of about 590,000 characters**. Chapter 6 (configuration file), 15 (environment variables), 17 (commands), 19.4 (UEFI Secure Boot and shim), 19.5 (generation number based revocation). **No formal grammar** (D4). Not in `D:\reference\info` (binutils, coreutils, gcc, gdb, glibc, make only) |

### Windows boot manager and BCD

| Source | Used for | State |
|---|---|---|
| Microsoft Learn, BCD system store settings for UEFI-based platforms (`learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/bcd-system-store-settings-for-uefi`) | `win.paths` | Web-read, about 1,300 words: {bootmgr} `\EFI\Microsoft\Boot\bootmgfw.efi`, {fwbootmgr}, the loader object (device, path `\Windows\system32\winload.efi`, osdevice, systemroot), {memdiag} `memtest.efi`, {default}, {current}, displayorder |
| Microsoft Learn, `bcdedit /set` | `win.bcd.elements` | Web-read, about 4,000 words: option **names** only, no element identifiers |
| Archived WMI provider page `previous-versions/windows/desktop/bcd/bcdosloaderelementtypes` | `win.bcd.elements` | Web-read, about 2,100 words: prints identifiers such as OSDevice 0x21000001, SystemRoot 0x22000002, NxPolicy 0x25000020. The sibling pages (library, bootmgr, memdiag element types, device element, object types) were **not fetched** |
| BCD hive layout (`Objects\{GUID}\Elements\<id>\Element`) | `win.bcd.hive`, `win.bcd.objects` | **Not found.** No Microsoft document in openspecs, msdocs or Learn states it. The registry hive format has no Microsoft specification either (`winhive` cites Suhanov's unofficial note and [MS-RRP] 3.1.5.27) |
| Windows boot manager internals (`bootmgr`, `winload`) | none | **Not found** beyond file names and PE subsystem 16 (`pekit` P11) |
| Real-image facts from `efikit`, `fatkit` and `pekit` (Windows Server 2025 evaluation VHDX, build 26100.1742) | `win.paths`, `win.bcd.real` | `\EFI\Microsoft\Boot\BCD` is 20,480 bytes and begins `regf`; `bootmgfw.efi` equals `BOOTX64.EFI` (2,759,624 bytes, AMD64, subsystem 10); the directory is stored as the long name `Boot` and the file as 8.3 `BOOTX64.EFI`, so lookups are case-insensitive |

### Owned by vmlinuxkit (not researched here)

| Source | State |
|---|---|
| UAPI-group Unified Kernel Image specification (`uapi-group.org/specifications/specs/unified_kernel_image/`) | `vmlinuxkit`'s session covers it. A boot entry that names a UKI is recorded by `bls.type1.names-image` and pointed at `vmlinuxkit` |
| Linux x86 boot protocol (`Documentation/arch/x86/boot.rst`), kernel EFI stub (`admin-guide/efi-stub.rst`), `ukify(1)` | `vmlinuxkit` |

## What the neighbours already record (do not redo)

| Neighbour | Owns | bootkit takes |
|---|---|---|
| `diskkit` | MBR container, records, 0xAA55, protective MBR, GUID type; BootCode is 440 bytes (`mbr.sector`, `mbr.record`, `mbr.validate`, `gpt.protective`); its `src/mbr.rs` does not model the code bytes. Its sources file still says UEFI is not in the corpus, now stale | the 440-byte slice; never re-parse records |
| `fatkit`, `ntfskit` | BPB, jump forms, signature (`fat.bpb.*`, `ntfs.boot.bpb`); no row models boot code | BPB end offset; the code bytes after it |
| `efikit` | Boot####, load options, device paths, ESP lookup, `BOOT*.EFI` table, signature lists; **holds no Microsoft path constants** | everything; Microsoft paths are bootkit's (`win.paths`) |
| `pekit` | section table, subsystem and machine, Authenticode digest; **no section-by-name lookup** (D2) | `SectionTable`, raw ranges, subsystem 16 fact P11 |
| `sbkit` | scaffold only; PLAN recommends SBAT evaluation lives there | bootkit parses, `sbkit` judges (D1) |
| `winhive` / `regfwire` | one-value hive reads in Python; redirect | a Rust hive reader with enumeration does not exist (D2) |
| `iso9660` | volume descriptors; El Torito explicitly unread | catalog parse is new (D5) |
| `vmlinuxkit` | kernel images including UKI | pointers only |

Cite what neighbours cite: UEFI 2.11 (`efikit`; `diskkit` cites 2.10, use 2.11 for new rows), MS-DTYP 2.3.4.2 for GUID byte
order (`vhdkit` R7), PE Format and Authenticode (`pekit` P1 to P24), fatgen103 (`fatkit` S1 to S34).

## Additional bodies of work and collections needed

Sources that should be added to `primarysource` (or fetched into `D:\reference`) so rows can cite a ref instead of a URL.
Sizes are the fetch tool's estimates, not measurements.

| # | Collection | Contents | Size | Rows blocked until it exists |
|---|---|---|---|---|
| C1 | **`uefi` served by MCP** (exists on disk) | restart the primarysource server so `uefi_*` tools expose UEFI 2.11 ch.3, 5, 13 | already 11 MB local | none blocked; rows cite the HTML path until then |
| C2 | **UAPI group specifications** | Boot Loader Specification, Discoverable Partitions, and the UKI specification (for `vmlinuxkit`) | 3 pages, about 14,000 words | `bls.*`, `bls.paths`, `bls.sort` (version-compare text) |
| C2b | **UAPI Version Format Specification** (UAPI.10, linked from the Boot Loader Specification's Sorting section) | the version comparison algorithm | one page | `bls.sort` |
| C3 | **shim documentation** | `SBAT.md`; shim README and `MokManager`/`SbatLevel` notes if they carry layout | about 3,300 words plus a few pages | `sbat.*` |
| C4 | **systemd boot documentation** | raw man XML of `systemd-boot`, `systemd-stub`, `loader.conf`, `bootctl`, `kernel-install`, and `BOOT_LOADER_INTERFACE.md` | about 30,000 words | `loaderconf.parse`, `loader.vars.names` |
| C5 | **GRUB manual** | the manual from gnu.org, chapters 6, 15, 16 (module list excluded), 17, 19 | whole manual about 590,000 characters; the used chapters perhaps a fifth | `grub.*`, `sbat.grub` |
| C6 | **El Torito and BIOS boot specifications** | El Torito 1.0 (a 74,514-byte PDF), BIOS Boot Specification 1.01 | a few dozen pages | `eltorito.*` (to cite by ref and to settle the Fig. 7 offset typo); BBS is optional |
| C7 | **Microsoft BCD documentation** | the Learn BCD pages and the archived WMI `bcd*elementtypes`, object-type and device-element pages | about 10 pages, 15,000 words | `win.bcd.elements`, `win.bcd.objects`, `win.bcd.devices`, `win.paths` |
| C8 | **Registry hive format** | Suhanov's unofficial note and [MS-RRP] 3.1.5.27 (already cited by `winhive`) | small | `win.bcd.hive` |
| C9 | **FAT and exFAT** | fatgen103 and the exFAT specification, in full (the exFAT read stopped at 100,000 characters) | about 160,000 characters (exFAT) | `vbr.fat.code`, `vbr.exfat.code` |
| C10 | **Kernel documentation** (for `vmlinuxkit`) | `boot.rst`, `efi-stub.rst` | about 7,000 words | none in bootkit |

## Not found

- A Microsoft specification of the BCD hive, its object types or element encodings (only an archived WMI enumeration).
- Any normative content of MBR or VBR boot code; a standalone MBR specification.
- UEFI CSM, BIOS Boot Specification 1.01 (copy unreachable), PnP BIOS text (irrelevant, unread).
- A formal grammar for `grub.cfg`; the `grubenv` block layout.
- `docs/sbat.md` in rhboot/shim (the document is `SBAT.md`); a `systemd.boot-entries` page.

## Unverified

- Every web-read name above came through a summarising fetch tool. `src.recheck` re-fetches raw text, records sha256 and
  date, and confirms each key name before a row is built.
- Name: `bootkit` was checked 2026-12-04 (`PLAN.md`); trademarks were not.

## Raw re-read (2026-12-05, closes `src.recheck` for two sources)

Fetched with `curl` (not a summarising tool), read in the parts the built rows use, and the examples used in tests are
taken from them:

| Source | sha256 of the fetched bytes | Confirmed |
|---|---|---|
| `https://raw.githubusercontent.com/rhboot/shim/main/SBAT.md` (30,072 bytes) | `d7662b1f5b24a1046b53da6b9adf49d5191e5ba50bf5d3318580f04e56720e69` | `.sbat` is "comma separated values, or more specifically ASCII encoded strings"; the six columns and their names; example `.sbat` and SbatLevel payloads (two-field lines `sbat,1`, `shim,1`, ...). **Not stated:** generation radix or range, blank lines, NUL padding, commas inside the URL: `src/sbat.rs` documents these as its own policy |
| `https://uapi-group.org/specifications/specs/boot_loader_specification/` (60,190 bytes of HTML) | `471509053b4c3620dd87d30f5a73298caa2832bdcec911a341f922af20b6844d` | Type #1 entries are UTF-8 text with single-newline lines; `#` lines are comments; first word is the key, "separated by one or more spaces from the value"; the 15 keys of `bls::KNOWN_KEYS`; `initrd`, `options`, `extra` may repeat; each entry "must include at least a `linux` or an `efi` key"; `uki` and `uki-url` descriptions; boot counting `+N` then optionally `-M` immediately before `.conf` or `.efi`, "tries left" and "tries done", a missing second counter is zero, a zero "tries left" is "bad". **Not stated:** blank lines, a key with no value, tabs, carriage returns: policy in `src/bls.rs` |

Read again 2026-12-12 from the same `SBAT.md` bytes for `sbat.level`: "UEFI SBAT Variable content" and the examples after it show the payload as lines of a name and a minimum generation number (`sbat,1`, `shim,1`, `grub,1`, `grub.fedora,2`), each ended by a line feed; "Generation-Based Revocation Scenarios" says the `sbat` line defines the version of the revocation metadata format and names global and product-specific minimum generation numbers. **Not stated:** a rule that a dot marks a product-specific name (read from the examples), any form for version-specific numbers, further fields, and any previous, latest or automatic policy.

Still to re-read raw: everything else listed as web-read above.

### Second raw re-read (2026-12-05, for the command line)

| Source | sha256 of the fetched bytes | Confirmed |
|---|---|---|
| `https://raw.githubusercontent.com/systemd/systemd/main/man/loader.conf.xml` (22,473 bytes) | `ec198bb00af74ffea73642e7f9c8e32c11a31e5f1e65fb382807660718a264fe` | UTF-8; lines separated by line feed; empty and `#` lines ignored; other lines are "an option name, followed by whitespace, and the option value"; the 14 option names in `loader::KNOWN_OPTIONS`; booleans `yes/y/true/t/on/1` and `no/n/false/f/off/0` (not interpreted yet). **Not stated:** that whitespace means space or tab only |
| `https://www.gnu.org/software/grub/manual/grub/grub.html` (1,136,066 bytes, read the whole file as text) | `ed9c8c1552b184f2292d8dbf00025de2194f4ba227060e01adf90aaa5c332fe3` | 17.1.1 `menuentry` signature with `--class`, `--users`, `--unrestricted`, `--hotkey`, `--id`, and "title always assigned to $1"; 17.1.2 `submenu`; the quoting section: backslash, single quotes (literal), double quotes (`$` and `\` special); the manual states no formal grammar. The scan in `src/grub.rs` is partial by design and says so |
| fatgen103 v1.03 (text extract, not in the corpus) | not hashed | `BS_jmpBoot` offset 0 size 3 with forms `EB ?? 90` and `E9 ?? ??`; `BS_OEMName` offset 3 size 8; `BPB_BytsPerSec` offset 11 |

### UAPI version order and sorting (2026-12-12, for `bls.sort`)

Fetched with `curl`; the Markdown sources were read whole (version format) or in the parts named (boot loader).

| Source | sha256 of the fetched bytes | Confirmed |
|---|---|---|
| `https://raw.githubusercontent.com/uapi-group/specifications/main/specs/version_format_specification.md` (UAPI.10 version 1.0, 6,493 bytes) | `4af6de333a2136c25df01d8ea8912302bededf5c25c5f1f641f92399ef48dc11` | the character set, the eight comparison steps and the examples, all of which are in `tests/bls.rs::bls_sort_versions`. **Open:** where to go after a step skips `~`, `-`, `^` or `.`; read literally, separators behind the mark are not skipped and the result is not transitive (`-_B`, `-B`, `-0B`): the reading taken is in `src/version.rs` |
| `https://raw.githubusercontent.com/uapi-group/specifications/main/specs/boot_loader_specification.md` (41,470 bytes) | `9f75843d3d964db3a9fab80ccd7e1b65f82b23b8ab15a8bc5df2910b3007f46f` | "Sorting" (four rules and three notes), "Alphanumerical Order", "Version Order". **Not stated:** how an absent `version` compares, whether an empty `sort-key` is set: policy in `src/bls.rs` |

The rendered page of the first, `https://uapi-group.org/specifications/specs/version_format_specification/` (17,468 bytes, sha256 `a5c8852dca986d41a4ac6ed58b5b031fe6024bffc26b787a21c008ac8ecfec0b`), was fetched too and not used.

### El Torito, built 2026-12-05 (`src/eltorito.rs`)

The specification text used is the `pdftotext` extraction of the Princeton web copy (`D:\temp\claude\bootkit-research\eltorito.txt`); the PDF was not viewed as a picture. Unverified readings, each also stated in the module documentation:

- multi-byte fields (Word, Dword) are **little-endian**: the text does not say so;
- the catalog entry is **32 bytes** (Figures 2 to 6 run from offset 0 to 1F); the prose says "20 byte entries ... 40 entries to the sector", which is hexadecimal without a marker;
- Figure 7 prints the catalog pointer at 47-4A and the following unused range as 4A-7FF (overlapping); the pointer is read as the four bytes 0x47 to 0x4A;
- the Section Entry Extension (Figure 6) has its byte labels shifted in the extraction; it is read as byte 0 = `0x44`, byte 1 bit 5 = another extension follows;
- the boot record sits at sector 17 of the last session and the sector size is 2048: the text says sector 11 (hexadecimal) and the ISO 9660 sector size is `iso9660`'s.

**Real-image check (2026-12-05).** `bootkit-cli eltorito` was run read-only on three real bootable ISOs supplied by the isokit session (kept outside every repository, not copied): `alpine-virt-3.25.0-x86_64.iso` (71,303,168 bytes, sha256 `185c413aa9120a3a44caa6a63f8591fd4780f20a551fd3f9a7c96851f3c83360`), `Core-17.1.iso` (20,658,176 bytes, md5 `8d5efae4cbf4ba463fa012d29e58918e`) and `debian-mini-amd64.iso` (67,108,864 bytes, sha256 `d69ef04351f88be12f06a226a5b798d561ad4fa317e4ec74f4cce6a621ff9b1e`). Results: the boot record is at sector 17 on all three; the catalog pointers (54, 36, 65) land on valid validation entries (platform 0), which confirms the **little-endian** reading and the **32-byte** entry; Alpine and Debian carry a default no-emulation entry, then a final section header (platform `0xEF`, one entry) and its section entry (the EFI image), then unrelated data in the same sector; Core carries one default entry and then zero padding. **The unrelated data after the last entry is why the parser follows the structure rather than reading the whole sector** (`End`). No real image had a Section Entry Extension, so that layout stays unverified.

### Third raw re-read (2026-12-12, `loader.vars.names` and `win.paths`)

Fetched with `curl`; copies under `D:\temp\claude\bootkit-research\raw\vars-paths\`, outside the repository. The systemd files are from the `main` branch (at commit `88e84c9f9de9516d669184dc9bc958c02304657c` when asked shortly after the fetch).

| Source | sha256 of the fetched bytes | Confirmed |
|---|---|---|
| `https://raw.githubusercontent.com/systemd/systemd/main/docs/BOOT_LOADER_INTERFACE.md` (18,029 bytes) | `73fa433b13b8bc8f83e2fcaf22dd6112595a7e9012298f0d2e145f0837fd8d6c` | the vendor UUID and 20 `Loader*` variable names |
| `https://raw.githubusercontent.com/systemd/systemd/main/man/systemd-boot.xml` (49,721 bytes) | `a114103b0216d27b082288b25c7e65a402f05e174e6e4659b8c3d10e67b4114a` | "EFI Variables": same UUID; adds `LoaderBootCountPath`, `LoaderConfigConsoleMode`, `LoaderEntryLastBooted`, `LoaderFirmwareInfo`, `LoaderFirmwareType`, `LoaderImageIdentifier`, and prints `LoaderTimeMenuUsec` |
| `https://raw.githubusercontent.com/systemd/systemd/main/man/systemd-stub.xml` (62,031 bytes) | `0d750ceaff005bd3a1fa87a1ff2ffbdf360ba68abd5b051e4606ea920eb4c12c` | "EFI Variables": same UUID; `Stub*` names except `StubFeatures`, and `LoaderBootSecret`; `StubTofuRecord-TOKEN` is described elsewhere on the page |
| `https://raw.githubusercontent.com/systemd/systemd/main/src/boot/boot.c` (166,402 bytes) | `aeabe44741b3d4072bd310050e7f098a0354bb067f37bc354516bea12f941bcb` | writes `LoaderTimeMenuUSec` (capital S): the spelling used here, since the man page differs from the code |
| `https://raw.githubusercontent.com/systemd/systemd/main/src/boot/stub.c` (72,600 bytes) | `e1dc4333f4b634fc25639bdc7a9760b744871d03e6cc43ad33ec44bac432bb07` | writes `StubFeatures` under the same vendor GUID; on neither man page read |
| `https://raw.githubusercontent.com/systemd/systemd/main/src/boot/tofu.c` (16,807 bytes) | `ed17f2620e529f42ae3ed6ba0d79443b62608b32c17d98147f03b6ef9cc14ef9` | `StubTofuRecord-%s` under the same vendor GUID |
| `https://raw.githubusercontent.com/systemd/systemd/main/src/boot/efi-efivars.h` (2,463 bytes) | `1bef016673a3215b4ebfe59be83e9dff3e500d07755d8cf473cdd1ba45078caf` | `LOADER_GUID` is 4a67b082-0a4c-41cf-b6c7-440b29bb8c4f |
| `https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/bcd-system-store-settings-for-uefi` (redirects to `?view=windows-11`; 47,166 bytes of HTML; `ms.date` 2021-10-07) | `65bad07d9bcd8d0fb0ba1f7effbe990771ced713faa75b0e28a90e01e19a9170` | `\EFI\Microsoft\Boot\bootmgfw.efi`; `\Windows\System32\winload.efi`, on the partition of the loader object, not the ESP; `\EFI\Microsoft\Boot\Memtest.efi` for UEFI (the page's BCD-template listing shows `\boot\memtest.exe`, not used here). **It does not state the BCD store's path** |
| `https://learn.microsoft.com/en-us/troubleshoot/azure/virtual-machines/windows/os-bootmgr-missing` (62,405 bytes of HTML; `ms.date` 2024-07-12) | `2b7f210567116b99c3bacab4b6f2d3b2c9aa545e1af749501c3b168d82b93825` | for Generation 2 (UEFI) VMs the store is `EFI\Microsoft\boot\bcd` on the EFI System Partition (a troubleshooting page, not a specification) |

Policy of this crate, not stated by any source read: variable names match exactly (case included); Windows paths match ignoring ASCII case, with `\` separators and a leading `\`. Left out: variables under other GUIDs (`FactoryResetRequest`, `ShimRetainProtocol`), variable values, `\boot\memtest.exe` and other BIOS locations.
