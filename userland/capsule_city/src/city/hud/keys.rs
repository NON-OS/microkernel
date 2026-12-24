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

//! The keys at the foot of the display: as many lines as the width takes at
//! the text size, each key whole on its line, never a word cut. The slider,
//! the street map and the notices over the keys stand on their top line.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_toolkit::paint::measure_ttf;

use super::style::{margin, small};

/// The keys of every mode, in the order the line gives them.
const KEYS: [&str; 11] = [
    "W Work",
    "Q City",
    "C Command",
    "S Spectate",
    "A Agora",
    "K Receipt",
    "I Proofs",
    "L Legend",
    "R Recordings",
    "Z Still",
    "Esc Close",
];

/// Between two keys on a line.
const GAP: &str = "   ";

/// The widest name of a look (looks.rs), so the room kept for the keys holds
/// whichever look is shown.
const WIDEST_LOOK: &str = "Neon megacity";

/// The first line's room, and each further line's, logical.
const FIRST: u32 = 22;
const NEXT: u32 = 18;

/// The lines of keys on a display `width` wide, the look named last.
pub fn lines(width: u32, look: &str) -> Vec<String> {
    let room = i32::try_from(width.saturating_sub(2 * margin())).unwrap_or(i32::MAX);
    let last = format!("D Look: {look}");
    let mut out = Vec::new();
    let mut line = String::new();
    for key in KEYS.iter().copied().chain(core::iter::once(last.as_str())) {
        let joined = format!("{line}{GAP}{key}");
        if line.is_empty() {
            line = String::from(key);
        } else if measure_ttf(&joined, small()) <= room {
            line = joined;
        } else {
            out.push(core::mem::replace(&mut line, String::from(key)));
        }
    }
    out.push(line);
    out
}

/// How much of the foot the keys take, logical: one line's room, and a
/// further line's for each line the widest look makes them wrap to.
pub fn band(width: u32) -> u32 {
    let n = lines(width, WIDEST_LOOK).len() as u32;
    FIRST + NEXT * n.saturating_sub(1)
}

/// The top of each line of keys on a display `height` tall, for `n` lines.
pub fn tops(height: u32, n: usize) -> impl Iterator<Item = u32> {
    let step = super::style::px(NEXT);
    let last = height.saturating_sub(margin() + super::style::px(14));
    (0..n).map(move |i| last.saturating_sub(step * (n - 1 - i) as u32))
}
