//! Version order: the UAPI.10 Version Format Specification 1.0.
//!
//! Source: UAPI group, read raw 2026-12-12 (`docs/sources.md`). The specification gives the
//! comparison as a loop of eight numbered steps; [`compare`] runs them in that order.
//!
//! Readings this module takes where the text is open:
//!
//! - A step that skips a `~`, `-`, `^` or `.` in both strings carries on with the next step, and
//!   the characters step 1 skips are skipped again right there. Without that, `-_B` is lower than
//!   `-B` while both equal `-0B`: not an order, although the specification defines one.
//! - Step 3 follows step 2 in the same round, so `1~~` is higher than `1~` (one `~` is skipped on
//!   each side, then only the first string has characters left), although the text also says a
//!   tilde starts a suffix that always sorts lower.
//! - The comparison works on bytes. Every byte of a non-ASCII character is outside the listed set.
//! - The specification says which characters a version string must not use; a string that uses them
//!   is compared all the same, as step 1 describes.
//!
//! Numbers are compared as digit strings, so no length of digit run overflows. The work is linear
//! in the length of the two strings.

use core::cmp::Ordering;

/// Compare two version strings. [`Ordering::Greater`] means `a` is the higher (newer) version.
///
/// [`Ordering::Equal`] does not mean the strings are the same: `007` equals `7`, and `1_` equals
/// `1`.
#[must_use]
pub fn compare(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        // Step 1.
        a = skip_others(a);
        b = skip_others(b);
        // Step 2.
        if let Some(order) = mark(&mut a, &mut b, b'~') {
            return order;
        }
        // Step 3.
        if a.is_empty() || b.is_empty() {
            return a.len().min(1).cmp(&b.len().min(1));
        }
        // Steps 4, 5 and 6.
        for m in *b"-^." {
            if let Some(order) = mark(&mut a, &mut b, m) {
                return order;
            }
        }
        let digit = |s: &[u8]| s.first().is_some_and(u8::is_ascii_digit);
        let order = if digit(a) || digit(b) {
            // Step 7: without leading zeros, the longer digit string is the bigger number.
            let x = take(&mut a, u8::is_ascii_digit);
            let y = take(&mut b, u8::is_ascii_digit);
            let (x, y) = (significant(x), significant(y));
            x.len().cmp(&y.len()).then_with(|| x.cmp(y))
        } else {
            // Step 8: ASCII order puts capitals first, and a prefix before the longer run.
            take(&mut a, u8::is_ascii_alphabetic).cmp(take(&mut b, u8::is_ascii_alphabetic))
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}

fn skip_others(mut s: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = s {
        if first.is_ascii_alphanumeric() || matches!(first, b'-' | b'.' | b'~' | b'^') {
            break;
        }
        s = rest;
    }
    s
}

/// The shared shape of steps 2 and 4 to 6: the string that starts with `m` is lower; when both do,
/// both marks are skipped, with any separators behind them.
fn mark(a: &mut &[u8], b: &mut &[u8], m: u8) -> Option<Ordering> {
    match (a.first() == Some(&m), b.first() == Some(&m)) {
        (true, false) => Some(Ordering::Less),
        (false, true) => Some(Ordering::Greater),
        (true, true) => {
            *a = skip_others(&a[1..]);
            *b = skip_others(&b[1..]);
            None
        }
        (false, false) => None,
    }
}

/// Split off the leading run of bytes `of` accepts.
fn take<'a>(s: &mut &'a [u8], of: fn(&u8) -> bool) -> &'a [u8] {
    let n = s.iter().position(|c| !of(c)).unwrap_or(s.len());
    let (head, tail) = s.split_at(n);
    *s = tail;
    head
}

fn significant(digits: &[u8]) -> &[u8] {
    let zeros = digits.iter().take_while(|&&c| c == b'0').count();
    &digits[zeros..]
}
