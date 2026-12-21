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

//! A line of words in the order it is shown.

use alloc::string::String;
use alloc::vec::Vec;

use super::class::{class, is_rtl, Class};
use super::levels::levels;
use super::order::{mirror, order};

/// One word of a line in visual order: its index among the words, and
/// whether it reads right to left, so it is drawn with `shown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub index: usize,
    pub reversed: bool,
}

/// Whether a line needs reordering: its paragraph runs right to left, or a
/// word in it does. A plain left-to-right line skips all of this.
pub fn needs_bidi(words: &[&str], rtl: bool) -> bool {
    rtl || words.iter().any(|w| w.chars().any(is_rtl))
}

/// The words of a line, in the order they are shown, for a paragraph that
/// runs right to left when `rtl`. Each space between two words is ordered
/// as a slot of its own at the lower of their two levels (UAX #9 N1, N2),
/// so a space between runs of two directions stays between the runs.
pub fn visual(words: &[&str], rtl: bool) -> Vec<Placed> {
    let classes: Vec<Class> = words.iter().map(|w| class(w)).collect();
    let lv = levels(&classes, rtl);
    let slots = (2 * lv.len()).saturating_sub(1);
    let seq: Vec<u8> = (0..slots).map(|j| lv[j / 2].min(lv[j.div_ceil(2)])).collect();
    order(&seq)
        .into_iter()
        .filter(|j| j % 2 == 0)
        .map(|j| Placed { index: j / 2, reversed: lv[j / 2] % 2 == 1 })
        .collect()
}

/// A right-to-left word as it is drawn left to right: its characters
/// reversed, its paired brackets mirrored.
pub fn shown(word: &str) -> String {
    word.chars().rev().map(mirror).collect()
}
