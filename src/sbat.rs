//! SBAT metadata text: the `.sbat` section of an image and the `SbatLevel` payload.
//!
//! Source: shim `SBAT.md` (read raw 2026-12-05). The text is ASCII comma separated values.
//! Each line is `component_name,component_generation` optionally followed by `vendor_name`,
//! `vendor_package_name`, `vendor_version` and `vendor_url`; the `SbatLevel` examples use only the
//! first two fields. This module **describes**; comparing generations against a level is
//! `sbkit`'s.
//!
//! [`parse_level`] reads an `SbatLevel` payload as the section "UEFI SBAT Variable content" shows it:
//! lines of a name and its minimum generation number. The names of the examples are a component
//! (`grub`) or a component, a dot and a product (`grub.fedora`, a product-specific number). The
//! section also mentions version-specific numbers but shows no form for them, and it describes no
//! "previous", "latest" or "automatic" policy, so none of these is interpreted.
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
    let mut out = Vec::new();
    for (n, line) in lines(data)? {
        let (component, generation, rest) = head(n, line)?;
        let mut f = rest.into_iter().flat_map(|r| r.splitn(4, ','));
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

/// The non-blank lines with their 1-based numbers, after the ASCII check and without NUL padding.
fn lines(data: &[u8]) -> Result<impl Iterator<Item = (usize, &str)>, SbatError> {
    let end = data.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    let text = core::str::from_utf8(&data[..end]).map_err(|_| SbatError::NotAscii)?;
    if !text.is_ascii() {
        return Err(SbatError::NotAscii);
    }
    Ok(text
        .split('\n')
        .enumerate()
        .filter(|(_, line)| !line.is_empty())
        .map(|(i, line)| (i + 1, line)))
}

/// The name, the generation and whatever follows the second comma.
fn head(n: usize, line: &str) -> Result<(&str, u32, Option<&str>), SbatError> {
    let mut f = line.splitn(3, ',');
    let component = f.next().unwrap_or("");
    if component.is_empty() {
        return Err(SbatError::EmptyComponent(n));
    }
    let gen_text = f.next().ok_or(SbatError::MissingGeneration(n))?;
    let generation = gen_text.parse().map_err(|_| SbatError::BadGeneration(n))?;
    Ok((component, generation, f.next()))
}

/// One line of an `SbatLevel` payload: a name and the minimum generation number set for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Minimum<'a> {
    /// The name as written.
    pub name: &'a str,
    /// The minimum generation number.
    pub generation: u32,
    /// Whatever follows the second comma, as written. The examples have nothing there, and it is
    /// not interpreted.
    pub rest: Option<&'a str>,
}

impl<'a> Minimum<'a> {
    /// `(component, product)` when the name has the product-specific form of the examples,
    /// `component.product`, split at the first dot; `None` for a name without a dot (a global
    /// number) or with nothing on one side of it.
    #[must_use]
    pub fn product_specific(&self) -> Option<(&'a str, &'a str)> {
        self.name
            .split_once('.')
            .filter(|(c, p)| !c.is_empty() && !p.is_empty())
    }
}

/// A parsed `SbatLevel` payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level<'a> {
    /// Every line, in file order, repeated names included.
    pub minimums: Vec<Minimum<'a>>,
}

impl Level<'_> {
    /// The generation on the first line named `sbat`, which "defines the version of the format of
    /// the revocation metadata itself"; `None` when there is no such line.
    #[must_use]
    pub fn format_generation(&self) -> Option<u32> {
        self.minimums
            .iter()
            .find(|m| m.name == "sbat")
            .map(|m| m.generation)
    }
}

/// Parse an `SbatLevel` payload (the variable's data) into its minimum generation
/// numbers. Nothing is compared and nothing is judged.
///
/// # Errors
///
/// See [`SbatError`].
pub fn parse_level(data: &[u8]) -> Result<Level<'_>, SbatError> {
    let mut minimums = Vec::new();
    for (n, line) in lines(data)? {
        let (name, generation, rest) = head(n, line)?;
        minimums.push(Minimum {
            name,
            generation,
            rest,
        });
    }
    Ok(Level { minimums })
}
