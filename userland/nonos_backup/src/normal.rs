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
//! One form of a password, whatever keyboard it was typed on.
//!
//! An accented letter can reach a program as one character or as the letter
//! and its accent after it, and the two look alike and differ in bytes. The
//! key is made of the first form, Unicode NFC, in UTF-8. The characters
//! taken are those whose NFC form is settled here: printable ASCII, Latin-1
//! and Latin Extended-A, and the euro sign, the accents joined to their
//! letters; a password with any other is refused, never turned into
//! something else.

use alloc::vec::Vec;

use nonos_lock::wipe::secure_zero;

use crate::accents::PAIRS;

/// Whether a password may hold `c` as it is typed.
pub fn takes(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{A0}'..='\u{17F}' | '\u{20AC}')
}

/// `letter` and the accent `mark` as one character, when there is one.
fn joined(letter: char, mark: char) -> Option<char> {
    let pair = (u16::try_from(letter as u32).ok()?, u16::try_from(mark as u32).ok()?);
    let at = PAIRS.iter().find(|(l, m, _)| (*l, *m) == pair)?;
    char::from_u32(u32::from(at.2))
}

/// The bytes the key is made of, wiped when they go.
pub struct Normal(Vec<u8>);

impl Normal {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Normal {
    fn drop(&mut self) {
        secure_zero(&mut self.0);
    }
}

/// `password` in that form; None when it holds a character none is taken
/// of, or is not UTF-8.
pub fn normal(password: &[u8]) -> Option<Normal> {
    let text = core::str::from_utf8(password).ok()?;
    /* Never longer than what was typed, so it never moves as it grows. */
    let mut out = Normal(Vec::new());
    out.0.try_reserve_exact(password.len()).ok()?;
    let mut put = |c: char| {
        let mut b = [0u8; 4];
        out.0.extend_from_slice(c.encode_utf8(&mut b).as_bytes());
        secure_zero(&mut b);
    };
    let mut held: Option<char> = None;
    for c in text.chars() {
        if takes(c) {
            held.replace(c).into_iter().for_each(&mut put);
        } else {
            held = Some(joined(held?, c)?);
        }
    }
    held.into_iter().for_each(&mut put);
    Some(out)
}
