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

//! One scene request, the line a composed shot sends the shell on a
//! development image: place the window of an app to an exact rectangle.
//! Pure, and bounded: a line past `LINE_MAX`, a label past `LABEL_MAX` or
//! with a control byte, a number that does not fit, and any other verb are
//! refused by name.

/// The longest request line.
pub const LINE_MAX: usize = 128;
/// The longest app label, as the shell list carries it.
pub const LABEL_MAX: usize = 64;
/// The largest coordinate or size a placement takes, in pixels.
pub const EDGE_MAX: u32 = 16_384;

/// A window rectangle in desktop pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// What a request asks of the shell; a label names an app as the list does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene<'a> {
    Place(&'a [u8], Rect),
}

/// Why a request line was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    TooLong,
    Verb,
    Label,
    Number,
}

/// The request `line` says: a verb, then its label and numbers, separated by
/// single spaces; `place` takes the label first and the four numbers last,
/// so a label may hold spaces of its own.
pub fn parse(line: &[u8]) -> Result<Scene<'_>, Refusal> {
    if line.is_empty() {
        return Err(Refusal::Empty);
    }
    if line.len() > LINE_MAX {
        return Err(Refusal::TooLong);
    }
    let (verb, rest) = split_once(line).ok_or(Refusal::Verb)?;
    match verb {
        b"place" => place(rest),
        _ => Err(Refusal::Verb),
    }
}

fn split_once(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = line.iter().position(|b| *b == b' ')?;
    Some((&line[..at], &line[at + 1..]))
}

fn label(text: &[u8]) -> Result<&[u8], Refusal> {
    let fits = !text.is_empty() && text.len() <= LABEL_MAX;
    let printable = text.iter().all(|b| (0x20..0x7F).contains(b));
    let trimmed = text.first() != Some(&b' ') && text.last() != Some(&b' ');
    (fits && printable && trimmed).then_some(text).ok_or(Refusal::Label)
}

fn number(text: &[u8]) -> Result<u32, Refusal> {
    if text.is_empty() || text.len() > 5 || !text.iter().all(u8::is_ascii_digit) {
        return Err(Refusal::Number);
    }
    let n = text.iter().fold(0u32, |n, d| n * 10 + u32::from(d - b'0'));
    (n <= EDGE_MAX).then_some(n).ok_or(Refusal::Number)
}

fn place(rest: &[u8]) -> Result<Scene<'_>, Refusal> {
    let mut cut = rest;
    let mut nums = [0u32; 4];
    for slot in nums.iter_mut().rev() {
        let at = cut.iter().rposition(|b| *b == b' ').ok_or(Refusal::Number)?;
        *slot = number(&cut[at + 1..])?;
        cut = &cut[..at];
    }
    let [x, y, w, h] = nums;
    if w == 0 || h == 0 {
        return Err(Refusal::Number);
    }
    Ok(Scene::Place(label(cut)?, Rect { x, y, w, h }))
}
