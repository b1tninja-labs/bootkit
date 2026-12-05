//! SBAT metadata text: the `.sbat` section of an image and the `SbatLevel` payload.
//!
//! Source: shim `SBAT.md` (read raw 2026-12-05). The text is ASCII comma separated values.
//! Each line is `component_name,component_generation` optionally followed by `vendor_name`,
//! `vendor_package_name`, `vendor_version` and `vendor_url`; the `SbatLevel` examples use only the
//! first two fields. This module **describes**; comparing generations against a level is
//! `sbkit`'s.
//!
//! Policies this module adds (the document does not state them): the generation is read as a
//! decimal `u32`; blank lines are skipped; trailing NUL bytes (section padding) are ignored;
//! everything after the fifth comma stays in the URL field.

use alloc::vec::Vec;
/// Why SBAT text was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SbatError {
    /// A byte outside ASCII.
    NotAscii,
    /// A line with no generation field (1-based line number).
    MissingGeneration(usize),
    /// A generation that is not a decimal `u32` (1-based line number).
    BadGeneration(usize),
    /// A line with an empty component name (1-based line number).
    EmptyComponent(usize),
}

/// One SBAT line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    /// `component_name`.
    pub component: &'a str,
    /// `component_generation`.
    pub generation: u32,
    /// `vendor_name`, when present.
    pub vendor_name: Option<&'a str>,
    /// `vendor_package_name`, when present.
    pub package_name: Option<&'a str>,
    /// `vendor_version`, when present.
    pub version: Option<&'a str>,
    /// `vendor_url`, when present.
    pub url: Option<&'a str>,
}

/// Parse SBAT text into its entries, in file order.
///
/// # Errors
///
/// See [`SbatError`].
pub fn parse(data: &[u8]) -> Result<Vec<Entry<'_>>, SbatError> {
    let end = data.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    let text = core::str::from_utf8(&data[..end]).map_err(|_| SbatError::NotAscii)?;
    if !text.is_ascii() {
        return Err(SbatError::NotAscii);
    }
    let mut out = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let n = i + 1;
        if line.is_empty() {
            continue;
        }
        let mut f = line.splitn(6, ',');
        let component = f.next().unwrap_or("");
        if component.is_empty() {
            return Err(SbatError::EmptyComponent(n));
        }
        let gen_text = f.next().ok_or(SbatError::MissingGeneration(n))?;
        let generation = gen_text.parse().map_err(|_| SbatError::BadGeneration(n))?;
        out.push(Entry {
            component,
            generation,
            vendor_name: f.next(),
            package_name: f.next(),
            version: f.next(),
            url: f.next(),
        });
    }
    Ok(out)
}
