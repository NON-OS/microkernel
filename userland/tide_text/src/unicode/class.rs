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
//! Membership in the generated tables, and whitespace as llama.cpp
//! tokenizer counts it (Unicode White_Space).

use super::letters::LETTERS;
use super::marks::MARKS;
use super::numbers::NUMBERS;
use super::punctuation::PUNCTUATION;
use super::symbols::SYMBOLS;

fn within(table: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    let at = table.partition_point(|(first, _)| *first <= c);
    at > 0 && c <= table[at - 1].1
}

pub fn is_letter(c: char) -> bool {
    within(LETTERS, c)
}

pub fn is_number(c: char) -> bool {
    within(NUMBERS, c)
}

pub fn is_punctuation(c: char) -> bool {
    within(PUNCTUATION, c)
}

pub fn is_symbol(c: char) -> bool {
    within(SYMBOLS, c)
}

pub fn is_mark(c: char) -> bool {
    within(MARKS, c)
}

pub fn is_space(c: char) -> bool {
    matches!(
        c as u32,
        0x09..=0x0D | 0x20 | 0x85 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F
            | 0x205F | 0x3000
    )
}
