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
//! Writing one body field by field, little-endian, refusing what a reader
//! would refuse: a text or a byte string past its limit.

use alloc::vec::Vec;

use crate::consts::MAX_TEXT;
use crate::error::{Error, Place};

pub struct Writer {
    pub out: Vec<u8>,
    place: Place,
}

impl Writer {
    pub fn new(place: Place) -> Writer {
        Writer { out: Vec::new(), place }
    }

    pub fn put(&mut self, b: &[u8]) {
        self.out.extend_from_slice(b);
    }

    pub fn u8(&mut self, v: u8) {
        self.out.push(v);
    }

    pub fn u16(&mut self, v: u16) {
        self.put(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.put(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.put(&v.to_le_bytes());
    }

    /// A count as u16, refused past `max`.
    pub fn count(&mut self, n: usize, max: usize, field: &'static str) -> Result<(), Error> {
        let fits = u16::try_from(n).ok().filter(|_| n <= max);
        self.u16(fits.ok_or(Error::TooLong { at: self.place, field })?);
        Ok(())
    }

    /// u16 length, then the bytes, refused past `max`.
    pub fn bytes(&mut self, b: &[u8], max: usize, field: &'static str) -> Result<(), Error> {
        self.count(b.len(), max, field)?;
        self.put(b);
        Ok(())
    }

    pub fn text(&mut self, s: &str, field: &'static str) -> Result<(), Error> {
        self.bytes(s.as_bytes(), MAX_TEXT, field)
    }
}
