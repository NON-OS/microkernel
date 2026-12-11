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

//! Look up an English mnemonic word across the entire dictionary.

use crate::wordlist::ENGLISH_WORDLIST;

/// Look up a typed word in the BIP39 list, case-insensitive over ASCII,
/// since users type recovery phrases in whatever case. Every entry is
/// compared on its first eight bytes (the longest word has eight) with no
/// early exit, and a match is kept under a mask, so the time depends on
/// the length of the typed word but not on which word it is.
pub fn word_index(word: &[u8]) -> Option<u16> {
    let mut found = 0u32;
    for (i, entry) in ENGLISH_WORDLIST.iter().enumerate() {
        let entry = entry.as_bytes();
        let mut diff = u32::from(word.len() != entry.len());
        for k in 0..8 {
            let x = word.get(k).map_or(0, u8::to_ascii_lowercase);
            let y = entry.get(k).map_or(0, u8::to_ascii_lowercase);
            diff |= u32::from(x ^ y);
        }
        let hit = ((diff | diff.wrapping_neg()) >> 31) ^ 1;
        found |= (i as u32 + 1) & core::hint::black_box(0u32.wrapping_sub(hit));
    }
    found.checked_sub(1).map(|i| i as u16)
}
