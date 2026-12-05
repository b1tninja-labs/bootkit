# Publishing to crates.io

Nothing here has been run. The crates are not published, `publish = false` is still set in both `Cargo.toml` files,
and the GitHub repository `b1tninja-labs/bootkit` was created (public) on 2026-12-05 at the owner's word; no tag has
been pushed and nothing is published. This page prepares the setup so that a release is a tag push. It follows the family template (`rdpkit`'s
`docs/publishing.md` and `.github/workflows/release.yml`, read 2026-12-05).

Trusted Publishing facts come from the crates.io page <https://crates.io/docs/trusted-publishing> as summarised in the
template; re-read that page before relying on a detail, since crates.io changes.

## What is prepared in the repository

- `.github/workflows/release.yml`: runs on `v*` tags; a `verify` job (tag equals the `bootkit` version, `cargo fmt
  --all --check`, `clippy --workspace -D warnings`, `cargo test --workspace`, `cargo doc` with `-D warnings`,
  `cargo package --list -p bootkit`) in front of a `publish` job in the GitHub environment `release` with
  `id-token: write`, using `rust-lang/crates-io-auth-action` and `cargo publish -p bootkit`. The action commit pins
  are the template's (checkout v6, `dtolnay/rust-toolchain` stable, crates-io-auth-action v1.0.6); update a pin
  deliberately. It publishes the library only.
- `Cargo.toml` metadata for both crates: `description`, `license` (Apache-2.0), `readme` (library), `repository`
  (`https://github.com/b1tninja-labs/bootkit`, created 2026-12-05), five keywords at most, `categories`,
  `rust-version` 1.85. Both crates set an `include` allow-list. `publish = false` is untouched.
- `ci.yml` still uses floating action tags; pin them the same way when it is next edited.

## What would ship (`cargo package --list -p bootkit`, 2026-12-05)

36 files, 101.8 KiB (33.8 KiB compressed), nothing uploaded; `cargo package` builds the archive locally only.

- Source: `src/{bls,grub,lib,loader,mbr,sbat,sector}.rs`.
- Tests: `tests/*.rs` (stubs and tests that build their inputs in memory; there are **no boot sectors, disk images,
  captures or other binary files** in the repository, and no specification text: `docs/sources.md` holds names, URLs,
  hashes and short descriptions, not quoted specifications).
- Documents: `README.md`, `CHANGELOG.md`, `ROADMAP.md`, `PLAN.md`, `AGENTS.md`, `CONTRIBUTING.md`, `LICENSE`,
  `docs/{layout,msrv,sources}.md`.
- Configuration: `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rustfmt.toml`, `rust-toolchain.toml`, `.gitignore`,
  `.cargo_vcs_info.json`.
- Not shipped: `.github/`, `.claude/`, `target/`, and `bootkit-cli/` (a separate package).

`bootkit-cli` would ship `src/main.rs`, `tests/bcd.rs`, `tests/cli.rs` and the manifest. Re-run the list before each
release; if a test ever needs a real boot sector or image, keep it out of the package with `exclude`.

## Packaging checks (2026-12-05)

- `cargo package -p bootkit` **verifies** (it builds the packaged copy): 36 files, 107.6 KiB (36.0 KiB compressed), chosen by an
  `include` allow-list in `Cargo.toml` (source, tests, markdown documents, `LICENSE`, configuration). No boot sector, image,
  capture or credential is in the list.
- `cargo package -p bootkit-cli` **cannot verify yet**: it fails with "no matching package named `bootkit` found" because
  the dependency is not on the crates.io index. Its list was checked only: `Cargo.toml`, `README.md`, `LICENSE`,
  `src/main.rs`, `tests/bcd.rs`, `tests/cli.rs`. It verifies after `bootkit` 0.1.0 is published.

## Path dependencies

(Already done 2026-12-05: `bootkit-cli` carries `version = "0.1.0"` next to its path.)

- `bootkit-cli/Cargo.toml`: `bootkit = { path = "..", version = "0.1.0" }`; publish `bootkit` first.
- `bootkit` has no dependency at all, and its dev-dependencies are none. Neighbour crates (`pekit`, `diskkit`,
  `efikit`, ...) are not dependencies; if a later row adds one, it must be published first.

## Publish order

1. `bootkit` (the library). No dependency, so it goes first.
2. `bootkit-cli`, only after `bootkit` is on the index and the dependency has a version. Whether the command-line tool
   is published at all is the owner's decision; `release.yml` does not publish it. Publishing it later needs its own
   Trusted Publishing entry (crates.io registers one repository, workflow file and environment per crate) and either a
   second job or a second workflow.

## One-time setup, in order (the user does these; an agent must not)

1. Check the name is still free: `https://crates.io/api/v1/crates/bootkit` answers 404 when free (names are first come).
   `PLAN.md` records it free on 2026-12-04; `bootkit-cli` was not looked up.
2. The GitHub repository exists (done 2026-12-05).
3. Remove `publish = false` from the crate to publish, only when the owner says to publish.
4. The owner publishes `0.1.0` once with an API token from a terminal (`cargo login`, then `cargo publish -p
   bootkit`). Trusted Publishing needs the crate to exist already; the token is never stored in a repository or given
   to an agent.
5. On crates.io: the crate's Settings, Trusted Publishing, Add, GitHub: owner `b1tninja-labs`, repository `bootkit`,
   workflow filename `release.yml`, environment `release`.
6. On GitHub: Settings, Environments, New environment named `release`, with required reviewers and a deployment tag
   rule. This is the human gate before any release.
7. Revoke the first API token on crates.io once Trusted Publishing works.

`cargo publish --dry-run` refuses a crate with `publish = false`, so it is not a check here; `cargo package --list` and
a local `cargo package` (which upload nothing) are.

## A release

Bump `version` in `Cargo.toml`, commit, tag `v<version>` and push the tag (the user does this). The workflow checks that
the tag matches the version, runs the checks, waits for the `release` environment approval, takes a short-lived token
and runs `cargo publish -p bootkit`. A published version cannot be deleted, only yanked.
