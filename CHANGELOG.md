# Changelog

## Unreleased (0.1.0, `publish = false`)

- `bls`: Boot Loader Specification Type #1 entry parser (`Entry`), the images an entry names
  (`Entry::images`; kernels and unified kernel images are named, never read), and boot-counting file
  names (`parse_boot_count`).
- `sbat`: parser for `.sbat` section and `SbatLevel` text.
- `mbr`: the 440-byte boot-code region of a master boot record, its extent, emptiness and a
  caller-supplied digest.
- `ROADMAP.md` (39 rows, 8 built) and `docs/sources.md` (sources and what is unverified).
