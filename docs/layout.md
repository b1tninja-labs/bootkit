# Crate layout

A single crate: `Cargo.toml`, `src/lib.rs`, `tests/`.

- Library code lives under `src/`; keep `lib.rs` to module declarations and re-exports.
- Integration tests live in `tests/` and use only the public API. Unit tests sit beside the code in
  `#[cfg(test)]` modules.
- Lints are configured in the manifest (`[lints]`), not with `#![...]` attributes scattered in files.

## Dependencies

The library is `no_std` with `alloc` and depends on published neighbour crates only (owner answer to D2,
2026-12-19), by version, never by path. Each is added with its reason, and must itself be `no_std`, Apache-2.0 and
need no more than Rust 1.85.

- `fatkit` 0.1.0 (Apache-2.0, `no_std` with `alloc`, MSRV 1.85, no cargo features, no dependencies of its own): decides
  FAT12/16 against FAT32 for `vbr::fat_code`, which needs the cluster-count rule of fatgen103 "FAT Type
  Determination" and must not duplicate it. Its types do not appear in `bootkit`'s public API.
- `pekit` 0.1.0 (crates.io, Apache-2.0 like this crate, `no_std` with `alloc`, no cargo features, MSRV 1.85 as here), added
  2026-12-19 after owner decision D2 allowed published sibling crates. Why: PE headers and the section table are
  `pekit`'s (`PLAN.md`), and `sbat.section` and `win.bootmgr.identify` need them; this crate does not re-parse PE.
  Used for `header::Headers`, `section::SectionTable`, `bytes::slice` and `Limits` only.
- The version requirement is against the crates.io release, never a path. `pekit::Error` appears in this crate's public
  error types (`sbat::SectionError::Pe`, the error of `win::identify`), so a breaking `pekit` release is a breaking
  release here.
- A new dependency needs its reason in the commit message and a line here.
