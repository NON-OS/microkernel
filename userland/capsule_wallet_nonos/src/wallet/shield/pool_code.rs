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

//! The check code of a nox1 address: the first twenty base32 letters of
//! SHA-256 over its 1,249 address bytes, in fours. Its first ten are the
//! fingerprint LONEWOLF shows. Twenty letters are 100 bits, so making
//! another address with the same code takes about 2 to the 100 tries. Pure.

use alloc::string::String;
use alloc::vec::Vec;

const ADDRESS: usize = 1_249;
const CHECKSUM: usize = 4;
const LETTERS: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
const CODE: usize = 20;

/* The bytes base32 `text` stands for; None for a letter it has not, or
 * bits left over that are not zero. */
fn bytes(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 5 / 8);
    let (mut held, mut bits) = (0u32, 0u32);
    for b in text.bytes() {
        let v = LETTERS.iter().position(|l| *l == b)? as u32;
        (held, bits) = (held << 5 | v, bits + 5);
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    (held == 0).then_some(out)
}

/// The code of the whole nox1 address `text`, or None when it is not one.
pub fn code(text: &str, sha256: fn(&[u8]) -> [u8; 32]) -> Option<String> {
    let all = bytes(text.strip_prefix("nox1")?).filter(|b| b.len() == ADDRESS + CHECKSUM)?;
    let digest = sha256(&all[..ADDRESS]);
    let bit = |i: usize| u32::from(digest[i / 8] >> (7 - i % 8) & 1);
    let mut out = String::with_capacity(CODE + CODE / 4);
    for n in 0..CODE {
        if n > 0 && n % 4 == 0 {
            out.push(' ');
        }
        let v = (0..5).fold(0, |v, k| v << 1 | bit(n * 5 + k));
        out.push(char::from(LETTERS[v as usize]));
    }
    Some(out)
}
