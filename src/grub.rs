//! A text scan of `grub.cfg`: menu entries, their commands and top-level `set` lines.
//!
//! Source: GRUB manual 17.1.1 (`menuentry title [--class=class] [--users=users] [--unrestricted]
//! [--hotkey=key] [--id=id] [arg ...] { command; ... }`), 17.1.2 (`submenu`) and the quoting section
//! (backslash, single quotes, double quotes), read raw 2026-12-05. **Nothing is evaluated or run**:
//! no variable expansion, no `if`/`for`/function, no `source`. The manual has no formal grammar, so this
//! is a deliberate partial scan (`ROADMAP.md` D4): words are split with the three quoting forms, `{`
//! and `}` outside quotes open and close blocks, and quotes do not span lines.

use alloc::string::String;
use alloc::vec::Vec;

/// Why the text was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrubError {
    /// The text is not valid UTF-8.
    NotUtf8,
}

/// `menuentry` or `submenu`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A `menuentry` block.
    Menuentry,
    /// A `submenu` block.
    Submenu,
}

/// One command line inside an entry: its words with quotes removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The command word.
    pub name: String,
    /// The remaining words.
    pub args: Vec<String>,
}

/// A `menuentry` or `submenu`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    /// Which keyword opened it.
    pub kind: EntryKind,
    /// The title, the first word that is not an option.
    pub title: String,
    /// The `--id` value, when given as `--id=x` or `--id x`.
    pub id: Option<String>,
    /// Every `--class` value.
    pub classes: Vec<String>,
    /// How many `submenu` blocks enclose it.
    pub submenu_depth: usize,
    /// The commands of its block, in order (for a `submenu`, only those directly in it).
    pub commands: Vec<Command>,
}

/// A top-level `set name=value` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    /// The variable name.
    pub name: String,
    /// The value with quotes removed, unexpanded.
    pub value: String,
}

/// The result of a scan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Entries in file order.
    pub entries: Vec<MenuEntry>,
    /// Top-level `set` lines.
    pub settings: Vec<Setting>,
}

/// Words of one line; `{` and `}` outside quotes are words of their own. A `#` at the start of a
/// word outside quotes ends the line.
fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut have = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\r' => {
                if have {
                    out.push(core::mem::take(&mut cur));
                    have = false;
                }
            }
            '#' if !have => break,
            '{' | '}' => {
                if have {
                    out.push(core::mem::take(&mut cur));
                    have = false;
                }
                out.push(String::from(c));
            }
            ';' => {
                if have {
                    out.push(core::mem::take(&mut cur));
                    have = false;
                }
                out.push(String::from(";"));
            }
            '\\' => {
                have = true;
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            '\'' => {
                have = true;
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    cur.push(q);
                }
            }
            '"' => {
                have = true;
                while let Some(q) = chars.next() {
                    match q {
                        '"' => break,
                        '\\' if matches!(chars.peek(), Some('$' | '"' | '\\')) => {
                            if let Some(n) = chars.next() {
                                cur.push(n);
                            }
                        }
                        _ => cur.push(q),
                    }
                }
            }
            _ => {
                have = true;
                cur.push(c);
            }
        }
    }
    if have {
        out.push(cur);
    }
    out
}

/// What each open `{` belongs to.
#[derive(Clone, Copy)]
enum Block {
    Entry(usize),
    Submenu,
    Other,
}

fn start_entry(kind: EntryKind, ws: &[String], depth: usize) -> MenuEntry {
    let mut title = None;
    let mut id = None;
    let mut classes = Vec::new();
    let mut i = 1;
    while i < ws.len() && ws[i] != "{" {
        let w = ws[i].as_str();
        if let Some(v) = w.strip_prefix("--id=") {
            id = Some(String::from(v));
        } else if w == "--id" {
            i += 1;
            if let Some(v) = ws.get(i).filter(|v| *v != "{") {
                id = Some(v.clone());
            }
        } else if let Some(v) = w.strip_prefix("--class=") {
            classes.push(String::from(v));
        } else if w == "--class" {
            i += 1;
            if let Some(v) = ws.get(i).filter(|v| *v != "{") {
                classes.push(v.clone());
            }
        } else if !w.starts_with("--") && title.is_none() {
            title = Some(String::from(w));
        }
        i += 1;
    }
    MenuEntry {
        kind,
        title: title.unwrap_or_default(),
        id,
        classes,
        submenu_depth: depth,
        commands: Vec::new(),
    }
}

/// Scan `grub.cfg` text.
///
/// # Errors
///
/// [`GrubError::NotUtf8`] when `data` is not UTF-8.
pub fn scan(data: &[u8]) -> Result<Config, GrubError> {
    let text = core::str::from_utf8(data).map_err(|_| GrubError::NotUtf8)?;
    let mut cfg = Config::default();
    let mut stack: Vec<Block> = Vec::new();
    let mut pending: Option<Block> = None;
    // How many of `stack` are submenus, kept here so that no line walks the whole stack: the depth
    // is chosen by the input.
    let mut submenus = 0;
    for line in text.split('\n') {
        let ws = words(line);
        let Some(first) = ws.first() else { continue };
        let opens = ws.iter().filter(|w| *w == "{").count();
        let closes = ws.iter().filter(|w| *w == "}").count();
        let kind = match first.as_str() {
            "menuentry" => Some(EntryKind::Menuentry),
            "submenu" => Some(EntryKind::Submenu),
            _ => None,
        };
        let mut new_block = None;
        if let Some(kind) = kind {
            cfg.entries.push(start_entry(kind, &ws, submenus));
            let idx = cfg.entries.len() - 1;
            new_block = Some(if kind == EntryKind::Submenu {
                Block::Submenu
            } else {
                Block::Entry(idx)
            });
        } else if first == "set" && stack.is_empty() {
            if let Some(w) = ws.get(1) {
                if let Some((n, v)) = w.split_once('=') {
                    cfg.settings.push(Setting {
                        name: String::from(n),
                        value: String::from(v),
                    });
                }
            }
        } else if first != "}" {
            // A command: attach to the innermost enclosing entry block, if any.
            if let Some(&Block::Entry(i)) = stack.last() {
                let mut it = ws.iter().filter(|w| *w != ";" && *w != "{" && *w != "}");
                if let Some(name) = it.next() {
                    cfg.entries[i].commands.push(Command {
                        name: name.clone(),
                        args: it.cloned().collect(),
                    });
                }
            }
        }
        // Brace bookkeeping: the first `{` of an entry line belongs to the entry; others are generic.
        let mut remaining_opens = opens;
        if let Some(b) = new_block {
            if remaining_opens > 0 {
                submenus += usize::from(matches!(b, Block::Submenu));
                stack.push(b);
                remaining_opens -= 1;
            } else {
                pending = Some(b); // the `{` is on a later line
            }
        } else if remaining_opens > 0 {
            if let Some(b) = pending.take() {
                submenus += usize::from(matches!(b, Block::Submenu));
                stack.push(b);
                remaining_opens -= 1;
            }
        }
        for _ in 0..remaining_opens {
            stack.push(Block::Other);
        }
        for _ in 0..closes {
            if matches!(stack.pop(), Some(Block::Submenu)) {
                submenus -= 1;
            }
        }
    }
    Ok(cfg)
}
