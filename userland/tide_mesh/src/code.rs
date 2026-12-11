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

//! The console code: eight decimal digits, drawn fresh for one pairing
//! attempt, shown on one machine and typed on the other. It is never sent;
//! each side proves its digits to the other one at a time (`shows.rs`).

use alloc::string::String;

use crate::MeshError;

pub const DIGITS: usize = 8;
const SPAN: u64 = 100_000_000;

#[derive(Clone, PartialEq, Eq)]
pub struct Code([u8; DIGITS]);

impl Code {
    /// A code from 32 fresh random bytes, every code as likely as any
    /// other: a draw past the last whole span of codes is passed over.
    pub fn fresh(random: &[u8; 32]) -> Result<Code, MeshError> {
        let whole = u64::MAX - u64::MAX % SPAN;
        let draws = random.chunks_exact(8).map(|c| c.iter().fold(0u64, |n, b| n << 8 | *b as u64));
        let mut n = draws.into_iter().find(|n| *n < whole).ok_or(MeshError::Key)? % SPAN;
        let mut digits = [0u8; DIGITS];
        for d in digits.iter_mut().rev() {
            *d = (n % 10) as u8;
            n /= 10;
        }
        Ok(Code(digits))
    }

    /// The code as its user typed it: eight digits, with any spaces or
    /// hyphens between them.
    pub fn typed(text: &str) -> Option<Code> {
        let mut digits = [0u8; DIGITS];
        let mut n = 0;
        for c in text.chars().filter(|c| !matches!(c, ' ' | '-')) {
            *digits.get_mut(n)? = c.to_digit(10)? as u8;
            n += 1;
        }
        (n == DIGITS).then_some(Code(digits))
    }

    /// The code as the console shows it: `1234-5678`.
    pub fn shown(&self) -> String {
        let mut out = String::new();
        for (i, d) in self.0.iter().enumerate() {
            if i == DIGITS / 2 {
                out.push('-');
            }
            out.push((b'0' + d) as char);
        }
        out
    }

    pub(crate) fn digit(&self, round: u8) -> u8 {
        self.0[usize::from(round) % DIGITS]
    }
}
