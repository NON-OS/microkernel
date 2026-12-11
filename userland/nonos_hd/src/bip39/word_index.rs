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

/// Each list entry as eight bytes, little-endian, zero padded (the
/// longest has eight), and its length.
static PACKED: [(u64, u64); 2048] = pack();

const fn pack() -> [(u64, u64); 2048] {
    let mut out = [(0u64, 0u64); 2048];
    let mut i = 0;
    while i < 2048 {
        let b = ENGLISH_WORDLIST[i].as_bytes();
        let mut k = 0;
        while k < b.len() {
            out[i].0 |= (b[k] as u64) << (8 * k);
            k += 1;
        }
        out[i].1 = b.len() as u64;
        i += 1;
    }
    out
}

/// Every byte with bit 5 set: an ASCII capital becomes its small letter,
/// and no other byte becomes a letter.
const FOLD: u64 = 0x2020_2020_2020_2020;

/// Look up a typed word in the BIP39 list, case-insensitive over ASCII,
/// since users type recovery phrases in whatever case. The word is packed
/// once into eight bytes; every entry is then compared with it, packed
/// bytes and length, with no branch, and a match is kept under a mask, so
/// the time does not depend on which word it is.
pub fn word_index(word: &[u8]) -> Option<u16> {
    let mut b = [0u8; 8];
    let m = word.len().min(8);
    b[..m].copy_from_slice(&word[..m]);
    let (key, len) = (u64::from_le_bytes(b) | FOLD, word.len() as u64);
    let mut found = 0u64;
    for (i, &(entry, n)) in PACKED.iter().enumerate() {
        let diff = (key ^ (entry | FOLD)) | (len ^ n);
        let hit = ((diff | diff.wrapping_neg()) >> 63) ^ 1;
        found |= (i as u64 + 1) & core::hint::black_box(0u64.wrapping_sub(hit));
    }
    found.checked_sub(1).map(|i| i as u16)
}
