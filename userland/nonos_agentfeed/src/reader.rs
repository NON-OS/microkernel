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

//! A body read field by field, refusing what is cut short, a closed value
//! outside its set, and a text that is too long or not UTF-8.

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;

use super::body::MAX_TEXT;

/// A body read field by field.
pub struct Reader<'a> {
    pub b: &'a [u8],
    pub at: usize,
}

impl Reader<'_> {
    pub fn take(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.b.len()).ok_or("cut short")?;
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
    }
    pub fn arr<const N: usize>(&mut self) -> Result<[u8; N], String> {
        self.take(N)?.try_into().map_err(|_| "cut short".to_string())
    }
    pub fn u8(&mut self) -> Result<u8, String> {
        Ok(self.arr::<1>()?[0])
    }
    pub fn closed(&mut self, max: u8) -> Result<u8, String> {
        let v = self.u8()?;
        (v <= max).then_some(v).ok_or(format!("{v} is outside its set"))
    }
    pub fn flag(&mut self) -> Result<bool, String> {
        Ok(self.closed(1)? == 1)
    }
    pub fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.arr()?))
    }
    pub fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.arr()?))
    }
    pub fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.arr()?))
    }
    pub fn u128(&mut self) -> Result<u128, String> {
        Ok(u128::from_le_bytes(self.arr()?))
    }
    pub fn text(&mut self) -> Result<String, String> {
        let n = usize::from(self.u16()?);
        if n > MAX_TEXT {
            return Err(format!("a text of {n} bytes is over {MAX_TEXT}"));
        }
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "a text that is not UTF-8".into())
    }
}
