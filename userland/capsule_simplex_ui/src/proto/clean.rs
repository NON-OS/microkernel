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

//! Every string the core hands over came off the network: a contact's name,
//! a message, a link, the words of an error. Each is held to a length and
//! loses the characters that would move or hide what is drawn around it
//! (control characters, and the bidirectional overrides that reorder a
//! line) before the window keeps it.

use alloc::string::String;

/// The longest display name kept, in bytes; SimpleX itself takes no more.
pub const NAME_MAX: usize = 128;
/// The longest message text kept, in bytes.
pub const TEXT_MAX: usize = 16 * 1024;
/// The longest link kept, in bytes; a longer one is no link of the core's.
pub const LINK_MAX: usize = 4096;
/// The longest error description kept, in bytes.
pub const WORDS_MAX: usize = 256;

/// The marks that reorder text drawn after them (U+202A to U+202E, U+2066
/// to U+2069), the zero-width space and the left-to-right and right-to-left
/// marks (U+200B, U+200E, U+200F).
fn reorders(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200B}' | '\u{200E}' | '\u{200F}')
}

/// The zero-width non-joiner and joiner (U+200C, U+200D). Persian writes
/// with the first and a joined emoji is made with the second, so a message
/// keeps both; a name, which must read as what it is, keeps neither.
fn joins(c: char) -> bool {
    matches!(c, '\u{200C}' | '\u{200D}')
}

/// `s` without the characters it may not carry, at most `max` bytes, cut at
/// a character's boundary. A message's text (`text`) keeps its newlines and
/// joiners; a name or an error's words keep neither.
fn keep(s: &str, max: usize, text: bool) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let c = if c == '\t' { ' ' } else { c };
        let dropped = c.is_control() || reorders(c) || joins(c);
        if dropped && !(text && (c == '\n' || joins(c))) {
            continue;
        }
        if out.len() + c.len_utf8() > max {
            break;
        }
        out.push(c);
    }
    out
}

/// A name as the window shows it: one line of at most NAME_MAX bytes.
pub fn name(s: &str) -> String {
    keep(s, NAME_MAX, false)
}

/// A message's text: its lines kept, at most TEXT_MAX bytes.
pub fn text(s: &str) -> String {
    keep(s, TEXT_MAX, true)
}

/// The words of an error: one line of at most WORDS_MAX bytes.
pub fn words(s: &str) -> String {
    keep(s, WORDS_MAX, false)
}

/// The most of a name a notice quotes, in bytes.
pub const QUOTE_MAX: usize = 48;

/// A name as a notice of the window's own words carries it: in quotes, so
/// it never reads as the window speaking, and cut to QUOTE_MAX bytes with
/// an ellipsis. The name is already clean (`name`).
pub fn quoted(s: &str) -> String {
    let mut cut = String::new();
    for c in s.chars() {
        if cut.len() + c.len_utf8() > QUOTE_MAX {
            cut.push('…');
            break;
        }
        cut.push(c);
    }
    alloc::format!("“{cut}”")
}

/// A link: None when it is longer than LINK_MAX or holds anything but the
/// visible ASCII a link is written in, since one character more or less
/// changes where it leads.
pub fn link(s: &str) -> Option<String> {
    let ok = !s.is_empty() && s.len() <= LINK_MAX && s.bytes().all(|b| b.is_ascii_graphic());
    ok.then(|| String::from(s))
}
