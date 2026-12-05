//! Boot Loader Specification Type #1 entries and boot-counting file names.
//!
//! Source: UAPI group Boot Loader Specification, read raw 2026-12-05 (`docs/sources.md`).
//! A Type #1 entry is a UTF-8 text file; lines starting with `#` are comments; the first word of
//! a line is the key, separated by one or more spaces from the value, which is the rest of the
//! line.
//!
//! An entry that names a kernel or a unified kernel image is **reported as naming one**; the
//! image itself is not read here (that is `vmlinuxkit`).
//!
//! Policies this module adds (the specification does not state them): blank lines are skipped, a
//! line with no space is a key with an empty value, only the space character separates key from
//! value, and a trailing carriage return stays in the value.

use alloc::vec::Vec;
/// Why an entry file was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlsError {
    /// The file is not valid UTF-8.
    NotUtf8,
}

/// A parsed Type #1 entry: the `(key, value)` pairs in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    pairs: Vec<(&'a str, &'a str)>,
}

/// What kind of image an entry key names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    /// `linux`: a kernel image.
    Linux,
    /// `uki`: a unified kernel image path.
    Uki,
    /// `uki-url`: a unified kernel image URL.
    UkiUrl,
    /// `efi`: an arbitrary EFI program.
    Efi,
}

/// An image an entry names, with the value as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageRef<'a> {
    /// The key that named it.
    pub kind: ImageKind,
    /// The path or URL as written.
    pub value: &'a str,
}

/// Directory of Type #1 entry files, relative to `$BOOT`.
pub const ENTRIES_DIR: &str = "/loader/entries/";
/// The companion file naming the entries' format.
pub const ENTRIES_SREL: &str = "/loader/entries.srel";
/// The content of [`ENTRIES_SREL`] for Type #1 (followed by a newline, per the specification).
pub const ENTRIES_SREL_CONTENT: &str = "type1";
/// Directory of Type #2 entries (unified kernel images), relative to `$BOOT`.
pub const TYPE2_DIR: &str = "/EFI/Linux/";
/// GPT partition type of the EFI System Partition, as the specification prints it.
pub const ESP_TYPE_GUID: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";
/// GPT partition type of the extended boot loader (XBOOTLDR) partition, as printed.
pub const XBOOTLDR_TYPE_GUID: &str = "bc13c2ff-59e6-4262-a352-b275fd6f7172";
/// MBR partition type ID of the boot partition.
pub const MBR_BOOT_TYPE: u8 = 0xEA;

fn name_ok(name: &str, suffix: &str) -> bool {
    !name.starts_with('.')
        && name.len() <= 255
        && name.ends_with(suffix)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'_' | b'.'))
}

/// True when `name` can be a Type #1 entry file: ends in `.conf`, does not start with `.`, only ASCII
/// letters, digits, `+`, `-`, `_` and `.`, at most 255 bytes.
#[must_use]
pub fn is_entry_file_name(name: &str) -> bool {
    name_ok(name, ".conf")
}

/// The same rules for a Type #2 entry file, which ends in `.efi`. The image is `vmlinuxkit`'s.
#[must_use]
pub fn is_type2_file_name(name: &str) -> bool {
    name_ok(name, ".efi")
}

/// Keys the specification names for Type #1 entries.
pub const KNOWN_KEYS: [&str; 15] = [
    "title",
    "version",
    "machine-id",
    "sort-key",
    "linux",
    "initrd",
    "efi",
    "uki",
    "uki-url",
    "options",
    "devicetree",
    "devicetree-overlay",
    "architecture",
    "profile",
    "extra",
];

impl<'a> Entry<'a> {
    /// Parse an entry file.
    ///
    /// # Errors
    ///
    /// [`BlsError::NotUtf8`] when `data` is not UTF-8.
    pub fn parse(data: &'a [u8]) -> Result<Self, BlsError> {
        let text = core::str::from_utf8(data).map_err(|_| BlsError::NotUtf8)?;
        let mut pairs = Vec::new();
        for line in text.split('\n') {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.split_once(' ') {
                Some((key, rest)) => pairs.push((key, rest.trim_start_matches(' '))),
                None => pairs.push((line, "")),
            }
        }
        Ok(Self { pairs })
    }

    /// Every pair, in file order, unknown keys included.
    #[must_use]
    pub fn pairs(&self) -> &[(&'a str, &'a str)] {
        &self.pairs
    }

    /// The first value of `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&'a str> {
        self.pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    /// Every value of `key`, in file order (`initrd`, `options` and `extra` may repeat).
    pub fn all<'s>(&'s self, key: &'s str) -> impl Iterator<Item = &'a str> + 's {
        self.pairs
            .iter()
            .filter(move |(k, _)| *k == key)
            .map(|(_, v)| *v)
    }

    /// Pairs whose key the specification does not name.
    pub fn unknown(&self) -> impl Iterator<Item = (&'a str, &'a str)> + '_ {
        self.pairs
            .iter()
            .copied()
            .filter(|(k, _)| !KNOWN_KEYS.contains(k))
    }

    /// The kernels, unified kernel images and EFI programs this entry names. Nothing is read
    /// from them; a caller wanting a kernel or UKI examined hands it to `vmlinuxkit`.
    #[must_use]
    pub fn images(&self) -> Vec<ImageRef<'a>> {
        self.pairs
            .iter()
            .filter_map(|&(k, v)| {
                let kind = match k {
                    "linux" => ImageKind::Linux,
                    "uki" => ImageKind::Uki,
                    "uki-url" => ImageKind::UkiUrl,
                    "efi" => ImageKind::Efi,
                    _ => return None,
                };
                Some(ImageRef { kind, value: v })
            })
            .collect()
    }
}

/// Boot counting parsed from an entry file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootCount {
    /// The "tries left" counter.
    pub tries_left: u32,
    /// The "tries done" counter; zero when the name has no second number.
    pub tries_done: u32,
    /// True when the name carried a `-` second number.
    pub has_tries_done: bool,
}

impl BootCount {
    /// An entry with no tries left is "bad"; otherwise it is "indeterminate". An entry without a
    /// counter is not counted at all (`parse_boot_count` returns `None`).
    #[must_use]
    pub fn is_bad(&self) -> bool {
        self.tries_left == 0
    }
}

/// Parse boot counting from a file name such as `entry+3-1.conf`.
///
/// The name must end in `.conf` or `.efi`; immediately before that suffix comes `+` and digits,
/// optionally followed by `-` and digits. Returns `None` when the name does not match, or a
/// counter does not fit a `u32`.
#[must_use]
pub fn parse_boot_count(file_name: &str) -> Option<BootCount> {
    let stem = file_name
        .strip_suffix(".conf")
        .or_else(|| file_name.strip_suffix(".efi"))?;
    let plus = stem.rfind('+')?;
    let counters = &stem[plus + 1..];
    let (left, done) = match counters.split_once('-') {
        Some((l, d)) => (l, Some(d)),
        None => (counters, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(left) || done.is_some_and(|d| !digits(d)) {
        return None;
    }
    Some(BootCount {
        tries_left: left.parse().ok()?,
        tries_done: done.map_or(Ok(0), str::parse).ok()?,
        has_tries_done: done.is_some(),
    })
}
