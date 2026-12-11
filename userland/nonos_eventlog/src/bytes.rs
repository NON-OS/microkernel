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
//! Little-endian reads and writes over a byte slice, the only way a record
//! bytes are taken apart or put together.

use alloc::vec::Vec;

use crate::error::LogError;

pub struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Cursor { bytes: input, at: 0 }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], LogError> {
        let Some(end) = self.at.checked_add(n) else { return Err(LogError::Truncated) };
        let Some(out) = self.bytes.get(self.at..end) else { return Err(LogError::Truncated) };
        self.at = end;
        Ok(out)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], LogError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub fn u8(&mut self) -> Result<u8, LogError> {
        Ok(self.array::<1>()?[0])
    }

    pub fn u16(&mut self) -> Result<u16, LogError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub fn u32(&mut self) -> Result<u32, LogError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub fn u64(&mut self) -> Result<u64, LogError> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    pub fn u128(&mut self) -> Result<u128, LogError> {
        Ok(u128::from_le_bytes(self.array()?))
    }

    /// A text field: a u16 length, then that many bytes of UTF-8.
    pub fn text(&mut self) -> Result<&'a str, LogError> {
        let n = self.u16()? as usize;
        if n > crate::MAX_TEXT {
            return Err(LogError::TextTooLong);
        }
        core::str::from_utf8(self.take(n)?).map_err(|_| LogError::NotUtf8)
    }

    /// The body must be read to its last byte: a record has one encoding.
    pub fn finish(&self) -> Result<(), LogError> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(LogError::TrailingBytes)
        }
    }
}

pub struct Put<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> Put<'a> {
    pub fn new(out: &'a mut Vec<u8>) -> Self {
        Put { out }
    }

    pub fn bytes(&mut self, b: &[u8]) -> &mut Self {
        self.out.extend_from_slice(b);
        self
    }

    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.bytes(&[v])
    }

    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    pub fn u64(&mut self, v: u64) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    pub fn u128(&mut self, v: u128) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    /// Callers check the length against MAX_TEXT first (`check_text`).
    pub fn text(&mut self, s: &str) -> &mut Self {
        self.u16(s.len() as u16).bytes(s.as_bytes())
    }
}
