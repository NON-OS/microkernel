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
//! A bounded little-endian reader over the bytes of the header.

use core::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GgufError {
    /// The header runs past the bytes given; read more of the file and
    /// parse again.
    Short,
    BadMagic,
    UnsupportedVersion(u32),
    UnknownValueType(u32),
    UnknownTensorType(u32),
    /// A count, dimension or offset that cannot describe a real file.
    Malformed,
    /// A key a model needs is absent or of another type.
    Missing,
}

pub struct Cursor<'a> {
    pub bytes: &'a [u8],
    pub at: usize,
}

impl<'a> Cursor<'a> {
    pub fn take(&mut self, n: u64) -> Result<Range<usize>, GgufError> {
        let n = usize::try_from(n).map_err(|_| GgufError::Malformed)?;
        let end = self.at.checked_add(n).ok_or(GgufError::Malformed)?;
        if end > self.bytes.len() {
            return Err(GgufError::Short);
        }
        let r = self.at..end;
        self.at = end;
        Ok(r)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], GgufError> {
        let r = self.take(N as u64)?;
        let mut out = [0; N];
        out.copy_from_slice(&self.bytes[r]);
        Ok(out)
    }

    pub fn u32(&mut self) -> Result<u32, GgufError> {
        self.array().map(u32::from_le_bytes)
    }

    pub fn u64(&mut self) -> Result<u64, GgufError> {
        self.array().map(u64::from_le_bytes)
    }

    /// A string: its u64 length, then its bytes, returned as their range.
    pub fn string(&mut self) -> Result<Range<usize>, GgufError> {
        let n = self.u64()?;
        self.take(n)
    }
}
