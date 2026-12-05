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

/// A value read according to the option's grammar in `loader.conf(5)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpreted<'a> {
    /// A boolean: `yes/y/true/t/on/1` or `no/n/false/f/off/0`.
    Bool(bool),
    /// A whole number (seconds, or a console mode number).
    Number(u32),
    /// One of the words the manual lists for that option.
    Keyword(&'a str),
    /// Free text kept as written (`default` globs, unknown options).
    Text(&'a str),
    /// A value the option's grammar does not allow.
    Invalid,
}

fn parse_bool(v: &str) -> Option<bool> {
    match v {
        "yes" | "y" | "true" | "t" | "on" | "1" => Some(true),
        "no" | "n" | "false" | "f" | "off" | "0" => Some(false),
        _ => None,
    }
}

fn number_or_keyword<'a>(v: &'a str, words: &[&str]) -> Interpreted<'a> {
    if let Ok(n) = v.parse::<u32>() {
        Interpreted::Number(n)
    } else if let Some(w) = words.iter().find(|w| **w == v) {
        Interpreted::Keyword(&v[..w.len()])
    } else {
        Interpreted::Invalid
    }
}

fn keyword<'a>(v: &'a str, words: &[&str]) -> Interpreted<'a> {
    if words.contains(&v) {
        Interpreted::Keyword(v)
    } else {
        Interpreted::Invalid
    }
}

/// Read `opt.value` under the grammar the manual gives for `opt.name`; unknown options and
/// `default` stay [`Interpreted::Text`]. Case is significant: the manual does not say otherwise.
#[must_use]
pub fn interpret<'a>(opt: &Option_<'a>) -> Interpreted<'a> {
    let v = opt.value;
    match opt.name {
        "editor" | "auto-entries" | "auto-firmware" | "auto-reboot" | "auto-poweroff" | "beep" => {
            parse_bool(v).map_or(Interpreted::Invalid, Interpreted::Bool)
        }
        "timeout" => number_or_keyword(v, &["menu-disabled", "menu-hidden", "menu-force"]),
        "console-mode" => match v.parse::<u32>() {
            Ok(n @ 0..=2) => Interpreted::Number(n),
            Ok(_) => Interpreted::Invalid,
            Err(_) => keyword(v, &["auto", "max", "keep"]),
        },
        "secure-boot-enroll" => keyword(v, &["if-safe", "manual", "off", "force"]),
        "secure-boot-enroll-action" => keyword(v, &["reboot", "shutdown"]),
        "secure-boot-enroll-timeout-sec" => number_or_keyword(v, &["hidden"]),
        "reboot-on-error" => keyword(v, &["yes", "no", "auto"]),
        "log-level" => keyword(
            v,
            &[
                "emerg", "alert", "crit", "err", "warning", "notice", "info", "debug",
            ],
        ),
        _ => Interpreted::Text(v),
    }
}
