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

//! A word's direction, from its first strong character.

/// The bidi class of a word: left to right, right to left (Hebrew, Arabic
/// and their neighbours), a number, or neutral (spaces and punctuation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    L,
    R,
    Num,
    N,
}

/// Whether `ch` is in a right-to-left block: Hebrew, Arabic, Syriac,
/// Thaana, NKo, Samaritan, Mandaic and the Arabic presentation forms.
pub fn is_rtl(ch: char) -> bool {
    matches!(ch as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x1EE00..=0x1EEFF)
}

/// The class of `word`: that of its first strong character, else a number
/// if it holds a digit, else neutral.
pub fn class(word: &str) -> Class {
    let mut num = false;
    for ch in word.chars() {
        if is_rtl(ch) {
            return Class::R;
        }
        if ch.is_alphabetic() {
            return Class::L;
        }
        num |= ch.is_numeric();
    }
    if num {
        Class::Num
    } else {
        Class::N
    }
}
