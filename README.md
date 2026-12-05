# bootkit

Read-only, sans-I/O examiner for boot artifacts: BIOS boot code, Windows boot manager and BCD entries, Linux unified kernel images and boot entries, shim and SBAT metadata

Status: scaffold. Nothing here is implemented beyond `name()`.

## Use

    cargo add bootkit    # after the first publish; the name is not yet reserved
    cargo run

## Develop

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    cargo doc --no-deps

Minimum supported Rust version: 1.85 (see `docs/msrv.md`). Contributing: `CONTRIBUTING.md`.
