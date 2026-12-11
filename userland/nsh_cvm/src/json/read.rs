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

//! The tokens of the strict JSON reader: white space, punctuation, the
//! literal words, strings without escapes, non-negative integers, and
//! comma-separated lists.

use alloc::vec::Vec;

pub(super) struct Reader<'a> {
    pub(super) b: &'a [u8],
    pub(super) at: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn blank(&mut self) {
        while matches!(self.b.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    pub(super) fn eat(&mut self, c: u8) -> Option<()> {
        self.blank();
        (self.b.get(self.at) == Some(&c)).then(|| self.at += 1)
    }

    pub(super) fn word(&mut self, w: &[u8]) -> Option<()> {
        let end = self.at.checked_add(w.len())?;
        (self.b.get(self.at..end)? == w).then(|| self.at = end)
    }

    pub(super) fn string(&mut self) -> Option<&'a [u8]> {
        self.eat(b'"')?;
        let start = self.at;
        let len = self.b.get(start..)?.iter().position(|&c| c == b'"' || c == b'\\' || c < 0x20)?;
        self.at = start + len;
        self.eat(b'"')?;
        Some(&self.b[start..start + len])
    }

    pub(super) fn int(&mut self) -> Option<u64> {
        let start = self.at;
        while self.b.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        let digits = &self.b[start..self.at];
        if digits.is_empty() || (digits.len() > 1 && digits[0] == b'0') {
            return None;
        }
        let n = digits
            .iter()
            .try_fold(0u64, |n, &d| n.checked_mul(10)?.checked_add(u64::from(d - b'0')));
        let fraction = matches!(self.b.get(self.at), Some(b'.' | b'e' | b'E'));
        n.filter(|_| !fraction)
    }

    pub(super) fn list<T>(
        &mut self,
        close: u8,
        mut one: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<Vec<T>> {
        let mut out = Vec::new();
        if self.eat(close).is_some() {
            return Some(out);
        }
        loop {
            out.push(one(self)?);
            if self.eat(close).is_some() {
                return Some(out);
            }
            self.eat(b',')?;
        }
    }
}
