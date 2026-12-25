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

//! What pasted text keeps, and what a paste at the prompt does with it.
//!
//! Printable characters, tabs and line ends are kept. Every other control
//! character is dropped, and so are the marks that turn text right to left
//! and back, with which a line reads one way on the screen and runs another.

use alloc::string::String;
use alloc::vec::Vec;

/// The marks that set the direction text is drawn in.
pub fn is_bidi(c: char) -> bool {
    matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Whether a pasted character is kept as it is.
pub fn keeps(c: char) -> bool {
    !is_bidi(c) && (c == '\t' || c == '\n' || !c.is_control())
}

/// `text` with what is not kept left out, its line ends all one newline.
/// The count is of the characters left out, line ends not among them.
pub fn clean(text: &str) -> (String, usize) {
    let (mut out, mut dropped) = (String::with_capacity(text.len()), 0);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push('\n');
            }
            c if keeps(c) => out.push(c),
            _ => dropped += 1,
        }
    }
    (out, dropped)
}

/// How many lines of `text`, cleaned, hold more than white space.
pub fn line_count(text: &str) -> usize {
    text.split('\n').filter(|l| !l.trim().is_empty()).count()
}

/// What a paste at the prompt is.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// The clipboard held something other than text.
    NotText,
    /// Nothing but white space.
    Empty,
    /// One line, put on the prompt and not run.
    Line(String),
    /// More than one line: each runs as a command, once the person agrees.
    Lines(Vec<String>),
    /// This line, counted from one, is longer than a command line holds.
    TooLong(usize),
}

/// Read `bytes`, the clipboard's text, as a paste at the prompt. A
/// character cut at the end of the buffer is dropped; any other byte that
/// is not text refuses the whole paste. Lines are trimmed and blank ones
/// left out. With the plan comes the count of characters left out.
pub fn plan(bytes: &[u8], line_max: usize) -> (Plan, usize) {
    let text = match core::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) if e.error_len().is_none() => {
            core::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap_or_default()
        }
        Err(_) => return (Plan::NotText, 0),
    };
    let (text, dropped) = clean(text);
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|l| l.replace('\t', " ").trim().into())
        .filter(|l: &String| !l.is_empty())
        .collect();
    // One line is only put on the prompt, where a cut is seen; more run.
    match lines.iter().position(|l| l.len() > line_max) {
        Some(at) if lines.len() > 1 => return (Plan::TooLong(at + 1), dropped),
        _ => {}
    }
    let plan = match lines.len() {
        0 => Plan::Empty,
        1 => Plan::Line(lines.pop().unwrap_or_default()),
        _ => Plan::Lines(lines),
    };
    (plan, dropped)
}
