// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! Git's config syntax, strictly: what `git config` itself reads and writes.
//!
//! `walk` (parse.rs) is lenient on purpose, for the remotes a clone records.
//! A value that names who made a commit is read the way git reads it, or not
//! at all: names and sections are matched without regard to case, a value
//! may be quoted, carries `\\`, `\"`, `\n`, `\t` and `\b` escapes, ends at an
//! unquoted `#` or `;`, and loses unquoted whitespace at either end. A line
//! git would reject makes the file an error here too, with its line number,
//! rather than a value guessed from it.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// A config file git itself would refuse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    /// The 1-based line it was refused at.
    pub line: usize,
}

/// One `name = value` entry: its section (lowercased), subsection (as
/// written), key (lowercased), value (unquoted and unescaped) and the line
/// it starts on. A key with no `=` has no value (None): git reads it as a
/// boolean true, but as a string it is missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub section: String,
    pub subsection: Option<String>,
    pub key: String,
    pub value: Option<String>,
    pub line: usize,
}

/// Every entry of `text`, in file order.
pub fn entries(text: &str) -> Result<Vec<Entry>, ConfigError> {
    let mut out = Vec::new();
    let mut section: Option<(String, Option<String>)> = None;
    let mut lines = text.split('\n').enumerate().peekable();
    while let Some((at, raw)) = lines.next() {
        let n = at + 1;
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let body = line.trim_start_matches([' ', '\t']);
        if body.is_empty() || body.starts_with('#') || body.starts_with(';') {
            continue;
        }
        let mut rest = body;
        if rest.starts_with('[') {
            let (head, after) = header(rest).ok_or(ConfigError { line: n })?;
            section = Some(head);
            rest = after.trim_start_matches([' ', '\t']);
            if rest.is_empty() || rest.starts_with('#') || rest.starts_with(';') {
                continue;
            }
        }
        let Some((sec, sub)) = section.clone() else {
            return Err(ConfigError { line: n });
        };
        let key_end =
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(rest.len());
        let key = &rest[..key_end];
        if key.is_empty() || !key.as_bytes()[0].is_ascii_alphabetic() {
            return Err(ConfigError { line: n });
        }
        let after_key = rest[key_end..].trim_start_matches([' ', '\t']);
        let value =
            if after_key.is_empty() || after_key.starts_with('#') || after_key.starts_with(';') {
                None
            } else if let Some(v) = after_key.strip_prefix('=') {
                // A value may run onto the next line after a trailing backslash.
                let mut joined = String::from(v);
                while joined.ends_with('\\') && !ends_escaped(&joined) {
                    joined.pop();
                    match lines.next() {
                        Some((_, next)) => joined.push_str(next.strip_suffix('\r').unwrap_or(next)),
                        None => return Err(ConfigError { line: n }),
                    }
                }
                Some(value(&joined).ok_or(ConfigError { line: n })?)
            } else {
                return Err(ConfigError { line: n });
            };
        out.push(Entry {
            section: sec,
            subsection: sub,
            key: key.to_ascii_lowercase(),
            value,
            line: n,
        });
    }
    Ok(out)
}

/// Git's `isspace`: space, tab, newline and carriage return, no others.
fn blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

/// Whether the backslash ending `s` is itself escaped (an even run of them).
fn ends_escaped(s: &str) -> bool {
    s.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 0
}

/// A `[section]`, `[section "subsection"]` or legacy `[section.sub]` header
/// at the start of `s`, and what follows its `]`.
fn header(s: &str) -> Option<((String, Option<String>), &str)> {
    let inner = &s[1..];
    let name_end = inner.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.'))?;
    let name = &inner[..name_end];
    if name.is_empty() {
        return None;
    }
    let rest = &inner[name_end..];
    if let Some(after) = rest.strip_prefix(']') {
        // The legacy dotted form lowercases the subsection too.
        return Some(match name.split_once('.') {
            Some((sec, sub)) if !sec.is_empty() && !sub.is_empty() => {
                ((sec.to_ascii_lowercase(), Some(sub.to_ascii_lowercase())), after)
            }
            Some(_) => return None,
            None => ((name.to_ascii_lowercase(), None), after),
        });
    }
    if name.contains('.') {
        return None;
    }
    let rest = rest.strip_prefix(' ')?.trim_start_matches(' ');
    let mut chars = rest.strip_prefix('"')?.char_indices();
    let mut sub = String::new();
    loop {
        let (i, c) = chars.next()?;
        match c {
            '"' => {
                let after = rest[1 + i + 1..].strip_prefix(']')?;
                return Some(((name.to_ascii_lowercase(), Some(sub)), after));
            }
            // In a subsection a backslash keeps the next character as is.
            '\\' => sub.push(chars.next()?.1),
            '\n' => return None,
            c => sub.push(c),
        }
    }
}

/// A raw value after its `=`: unquoted, unescaped, comment cut, and
/// unquoted whitespace at either end dropped and any inside turned to
/// spaces, as git's `parse_value`.
fn value(raw: &str) -> Option<String> {
    let mut out = String::new();
    let mut quoted = false;
    // Unquoted whitespace is held back and kept only if more follows.
    let mut pending = String::new();
    let mut started = false;
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if !quoted && blank(c) {
            // Each unquoted blank inside a value is kept as one space.
            if started {
                pending.push(' ');
            }
            continue;
        }
        if !quoted && (c == '#' || c == ';') {
            break;
        }
        out.push_str(&pending);
        pending.clear();
        started = true;
        match c {
            '"' => quoted = !quoted,
            '\\' => match chars.next()? {
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'b' => out.push('\u{8}'),
                _ => return None,
            },
            c => out.push(c),
        }
    }
    if quoted {
        return None;
    }
    Some(out)
}

/// The last entry `text` has for `section.key` (no subsection), the one
/// `git config --get` answers with: names compared without case.
pub fn get(text: &str, section: &str, key: &str) -> Result<Option<Entry>, ConfigError> {
    let found = entries(text)?.into_iter().rev().find(|e| {
        e.subsection.is_none()
            && e.section.eq_ignore_ascii_case(section)
            && e.key.eq_ignore_ascii_case(key)
    });
    Ok(found)
}

/// `value` as git writes it: quoted when it has whitespace at either end, a
/// comment character or a carriage return, with `\`, `"`, newline, tab and backspace escaped.
pub fn quote(value: &str) -> String {
    // A carriage return anywhere is quoted too: unquoted, it reads as a space.
    let needs =
        value.starts_with(blank) || value.ends_with(blank) || value.contains(['#', ';', '\r']);
    let mut out = String::new();
    if needs {
        out.push('"');
    }
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            c => out.push(c),
        }
    }
    if needs {
        out.push('"');
    }
    out
}

/// Why `set` changed nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetError {
    /// The file is one git would refuse.
    Syntax(ConfigError),
    /// The key has more than one value; git will not overwrite them all
    /// with one ("cannot overwrite multiple values with a single value").
    MultipleValues,
    /// The value holds a NUL, which no config file can carry: git's values
    /// are C strings.
    Nul,
}

/// `text` with `section.key` set to `value`: the existing entry for it
/// replaced in place, or a line added to the last `[section]` header, or a
/// new `[section]` at the end, as `git config section.key value` edits.
pub fn set(text: &str, section: &str, key: &str, value: &str) -> Result<String, SetError> {
    let existing = entries(text)
        .map_err(SetError::Syntax)?
        .into_iter()
        .filter(|e| {
            e.subsection.is_none()
                && e.section.eq_ignore_ascii_case(section)
                && e.key.eq_ignore_ascii_case(key)
        })
        .count();
    if existing > 1 {
        return Err(SetError::MultipleValues);
    }
    if value.contains('\0') {
        return Err(SetError::Nul);
    }
    let line = alloc::format!("\t{} = {}", key, quote(value));
    let lines: Vec<&str> =
        if text.is_empty() { Vec::new() } else { text.split_inclusive('\n').collect() };
    // Find the last entry line for the key, and the last plain header of
    // the section, by walking with the same reader one line at a time.
    let mut current: Option<(String, Option<String>)> = None;
    let mut last_entry = None;
    let mut last_header = None;
    for (i, raw) in lines.iter().enumerate() {
        let body = raw.trim_end_matches(['\n', '\r']).trim_start_matches([' ', '\t']);
        let mut rest = body;
        if rest.starts_with('[') {
            if let Some((head, after)) = header(rest) {
                if head.0.eq_ignore_ascii_case(section) && head.1.is_none() {
                    last_header = Some(i);
                }
                current = Some(head);
                rest = after.trim_start_matches([' ', '\t']);
            }
        }
        if rest.is_empty() || rest.starts_with('#') || rest.starts_with(';') {
            continue;
        }
        let in_section = current
            .as_ref()
            .is_some_and(|(s, sub)| s.eq_ignore_ascii_case(section) && sub.is_none());
        let name_end =
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(rest.len());
        if in_section && rest[..name_end].eq_ignore_ascii_case(key) && !rest.starts_with('[') {
            last_entry = Some(i);
        }
    }
    let mut out = String::new();
    match (last_entry, last_header) {
        (Some(at), _) => {
            // The entry's lines: the one it starts on, and any it runs onto.
            let mut end = at;
            while continues(&lines, end) && end + 1 < lines.len() {
                end += 1;
            }
            for (i, l) in lines.iter().enumerate() {
                if i == at {
                    // An entry on its header's own line keeps the header.
                    let body = l.trim_start_matches([' ', '\t']);
                    if body.starts_with('[') {
                        let close = body.find(']').map_or(0, |c| c + 1);
                        let indent = l.len() - body.len();
                        out.push_str(&l[..indent + close]);
                        out.push('\n');
                    }
                    out.push_str(&line);
                    out.push('\n');
                } else if i > at && i <= end {
                    continue;
                } else {
                    out.push_str(l);
                }
            }
        }
        (None, Some(header_at)) => {
            // After the header's whole logical line: an entry on the header
            // line may run onto the lines below it.
            let mut at = header_at;
            while continues(&lines, at) && at + 1 < lines.len() {
                at += 1;
            }
            for (i, l) in lines.iter().enumerate() {
                out.push_str(l);
                if i == at {
                    if !l.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str(&line);
                    out.push('\n');
                }
            }
        }
        (None, None) => {
            out.push_str(text);
            if !text.is_empty() && !text.ends_with('\n') {
                out.push('\n');
            }
            // A last value left running onto the next line would take the
            // new header into itself: end it on an empty line first.
            if lines.last().is_some_and(|l| {
                let l = l.trim_end_matches(['\n', '\r']);
                l.ends_with('\\') && !ends_escaped(l)
            }) {
                out.push('\n');
            }
            out.push('[');
            out.push_str(section);
            out.push_str("]\n");
            out.push_str(&line);
            out.push('\n');
        }
    }
    Ok(out)
}

/// Whether the entry on line `at` runs onto the next with a backslash, which
/// replacing that one line would cut in half.
fn continues(lines: &[&str], at: usize) -> bool {
    let l = lines[at].trim_end_matches(['\n', '\r']);
    l.ends_with('\\') && !ends_escaped(l)
}
