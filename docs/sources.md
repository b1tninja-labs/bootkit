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
  `uefi_*` tools are exposed** in this session although the corpus exists on disk (`D:\temp\claude\bootkit-research\eltorito.txt`); the PDF was not viewed as a picture. Unverified readings, each also stated in the module documentation:

- multi-byte fields (Word, Dword) are **little-endian**: the text does not say so;
- the catalog entry is **32 bytes** (Figures 2 to 6 run from offset 0 to 1F); the prose says "20 byte entries ... 40 entries to the sector", which is hexadecimal without a marker;
- Figure 7 prints the catalog pointer at 47-4A and the following unused range as 4A-7FF (overlapping); the pointer is read as the four bytes 0x47 to 0x4A;
- the Section Entry Extension (Figure 6) has its byte labels shifted in the extraction; it is read as byte 0 = `0x44`, byte 1 bit 5 = another extension follows;
- the boot record sits at sector 17 of the last session and the sector size is 2048: the text says sector 11 (hexadecimal) and the ISO 9660 sector size is `iso9660`'s.
