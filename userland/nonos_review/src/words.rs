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

//! What a listing id and a review text may hold.
//!
//! A listing id is what the market names: 1 to 128 bytes of a to z, 0 to
//! 9, dot, dash and underscore. A text is UTF-8 of at most 1024 bytes with
//! no control character but newline, none of the characters `hidden.rs`
//! lists, and no more than four combining marks in a row, so what a card
//! shows is what was signed. The joiners U+200C and U+200D stay, as
//! Persian, the scripts of India and emoji need them, and so do the emoji
//! presentation selectors U+FE0E and U+FE0F.

use crate::consts::{LISTING_MAX, TEXT_MAX};
use crate::hidden::{noncharacter, within, COMBINING, REFUSED};

/// The most combining marks one letter carries.
pub const MARKS_MAX: usize = 4;

pub fn listing_ok(id: &[u8]) -> bool {
    let allowed = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(b);
    (1..=LISTING_MAX).contains(&id.len()) && id.iter().all(allowed)
}

pub fn text_ok(text: &[u8]) -> bool {
    let Ok(s) = core::str::from_utf8(text) else { return false };
    let mut run = 0usize;
    let marks_ok = |c: char| {
        run = if within(&COMBINING, c) { run.saturating_add(1) } else { 0 };
        run <= MARKS_MAX
    };
    text.len() <= TEXT_MAX && s.chars().all(shown_as_is) && s.chars().all(marks_ok)
}

fn shown_as_is(c: char) -> bool {
    c == '\n' || !(c.is_control() || within(&REFUSED, c) || noncharacter(c))
}
