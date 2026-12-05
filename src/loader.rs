//! `loader.conf` of systemd-boot, as text.
//!
//! Source: systemd `loader.conf(5)`, raw `man/loader.conf.xml` read 2026-12-05 (`docs/sources.md`):
//! UTF-8, lines separated by line feed, empty lines and lines starting with `#` ignored, every other
//! line is an option name, whitespace, and the option value. Value grammars (booleans, `timeout`,
//! `console-mode`, ...) are **not** interpreted here; values are returned as written.
//!
//! Policy not in the source: whitespace is the space or tab character; a line with no whitespace is a
//! name with an empty value.

use alloc::vec::Vec;

/// Options `loader.conf(5)` lists.
pub const KNOWN_OPTIONS: [&str; 14] = [
    "default",
    "timeout",
    "console-mode",
    "editor",
    "auto-entries",
    "auto-firmware",
    "auto-reboot",
    "auto-poweroff",
    "beep",
    "secure-boot-enroll",
    "secure-boot-enroll-action",
    "secure-boot-enroll-timeout-sec",
    "reboot-on-error",
    "log-level",
];

/// Why a file was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderError {
    /// The file is not valid UTF-8.
    NotUtf8,
}

/// One `name value` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Option_<'a> {
    /// The option name as written.
    pub name: &'a str,
    /// The value as written, leading whitespace removed.
    pub value: &'a str,
    /// True when `name` is one `loader.conf(5)` lists.
    pub known: bool,
}

/// Parse `loader.conf` text into its lines, in file order.
///
/// # Errors
///
/// [`LoaderError::NotUtf8`] when `data` is not UTF-8.
pub fn parse(data: &[u8]) -> Result<Vec<Option_<'_>>, LoaderError> {
    let text = core::str::from_utf8(data).map_err(|_| LoaderError::NotUtf8)?;
    let mut out = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, value) = match line.find([' ', '\t']) {
            Some(i) => (&line[..i], line[i..].trim_start_matches([' ', '\t'])),
            None => (line, ""),
        };
        out.push(Option_ {
            name,
            value,
            known: KNOWN_OPTIONS.contains(&name),
        });
    }
    Ok(out)
}
