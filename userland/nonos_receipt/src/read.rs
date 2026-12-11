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
//! Reading one body field by field, little-endian, every length bounded.
//! Each read names its field, so a refusal says which one it was.

use alloc::string::String;
use alloc::vec::Vec;

use crate::consts::MAX_TEXT;
use crate::error::{Error, Place};

pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    place: Place,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], place: Place) -> Reader<'a> {
        Reader { bytes, at: 0, place }
    }

    pub fn place(&self) -> Place {
        self.place
    }

    /// The next `n` bytes.
    pub fn take(&mut self, n: usize, field: &'static str) -> Result<&'a [u8], Error> {
        let end = self.at.checked_add(n);
        let got = end.and_then(|e| self.bytes.get(self.at..e));
        let got = got.ok_or(Error::CutShort { at: self.place, field })?;
        self.at += n;
        Ok(got)
    }

    pub fn fixed<const N: usize>(&mut self, field: &'static str) -> Result<[u8; N], Error> {
        let b = self.take(N, field)?;
        let mut out = [0u8; N];
        out.copy_from_slice(b);
        Ok(out)
    }

    pub fn u8(&mut self, field: &'static str) -> Result<u8, Error> {
        Ok(self.fixed::<1>(field)?[0])
    }

    pub fn u16(&mut self, field: &'static str) -> Result<u16, Error> {
        Ok(u16::from_le_bytes(self.fixed(field)?))
    }

    pub fn u32(&mut self, field: &'static str) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.fixed(field)?))
    }

    pub fn u64(&mut self, field: &'static str) -> Result<u64, Error> {
        Ok(u64::from_le_bytes(self.fixed(field)?))
    }

    /// A flag: 0 or 1, nothing else.
    pub fn flag(&mut self, field: &'static str) -> Result<bool, Error> {
        match self.u8(field)? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(Error::Closed { at: self.place, field, value }),
        }
    }

    /// u16 length, then that many bytes, at most `max`.
    pub fn bytes(&mut self, max: usize, field: &'static str) -> Result<Vec<u8>, Error> {
        let n = usize::from(self.u16(field)?);
        if n > max {
            return Err(Error::TooLong { at: self.place, field });
        }
        Ok(self.take(n, field)?.to_vec())
    }

    /// u16 length, then that many bytes of UTF-8, at most MAX_TEXT.
    pub fn text(&mut self, field: &'static str) -> Result<String, Error> {
        let raw = self.bytes(MAX_TEXT, field)?;
        String::from_utf8(raw).map_err(|_| Error::Utf8 { at: self.place, field })
    }

    /// Whether every byte is read.
    pub fn done(&self) -> bool {
        self.at == self.bytes.len()
    }

    /// The bytes not yet read.
    pub fn rest(&mut self) -> &'a [u8] {
        let rest = self.bytes.get(self.at..).unwrap_or(&[]);
        self.at = self.bytes.len();
        rest
    }

    /// `value`, once every byte is read; Leftover otherwise.
    pub fn end<T>(&self, value: T) -> Result<T, Error> {
        match self.at == self.bytes.len() {
            true => Ok(value),
            false => Err(Error::Leftover(self.place)),
        }
    }
}
