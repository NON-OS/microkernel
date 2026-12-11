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

//! The properties of the writer: their names gathered once each in the strings
//! block, and their values as bytes, big-endian cells or strings.

use crate::fdt_write::{FdtWriteError, FdtWriter, FDT_PROP};

impl FdtWriter<'_> {
    /// The offset of `name` in the strings block, adding it if new.
    fn string(&mut self, name: &str) -> Result<u32, FdtWriteError> {
        let name = name.as_bytes();
        if name.contains(&0) || name.is_empty() {
            return Err(FdtWriteError::Malformed);
        }
        let used = &self.strings[..self.strings_len];
        let mut start = 0;
        while start < used.len() {
            let len = used[start..].iter().position(|b| *b == 0).unwrap_or(used.len() - start);
            if &used[start..start + len] == name {
                return u32::try_from(start).map_err(|_| FdtWriteError::NoStringSpace);
            }
            start += len + 1;
        }
        let at = self.strings_len;
        let end = at.checked_add(name.len() + 1).ok_or(FdtWriteError::NoStringSpace)?;
        let dst = self.strings.get_mut(at..end).ok_or(FdtWriteError::NoStringSpace)?;
        dst[..name.len()].copy_from_slice(name);
        dst[name.len()] = 0;
        self.strings_len = end;
        u32::try_from(at).map_err(|_| FdtWriteError::NoStringSpace)
    }

    /// A property of the open node, its value as given.
    pub fn prop(&mut self, name: &str, value: &[u8]) -> Result<(), FdtWriteError> {
        if self.depth == 0 {
            return Err(FdtWriteError::Malformed);
        }
        let name_off = self.string(name)?;
        let len = u32::try_from(value.len()).map_err(|_| FdtWriteError::NoSpace)?;
        self.put_u32(FDT_PROP)?;
        self.put_u32(len)?;
        self.put_u32(name_off)?;
        self.put(value)?;
        self.align()
    }

    pub fn prop_u32(&mut self, name: &str, v: u32) -> Result<(), FdtWriteError> {
        self.prop(name, &v.to_be_bytes())
    }

    /// Big-endian cells, as `reg` and `interrupts` are written.
    pub fn prop_cells(&mut self, name: &str, cells: &[u32]) -> Result<(), FdtWriteError> {
        if self.depth == 0 {
            return Err(FdtWriteError::Malformed);
        }
        let name_off = self.string(name)?;
        let len = cells
            .len()
            .checked_mul(4)
            .and_then(|l| u32::try_from(l).ok())
            .ok_or(FdtWriteError::NoSpace)?;
        self.put_u32(FDT_PROP)?;
        self.put_u32(len)?;
        self.put_u32(name_off)?;
        for c in cells {
            self.put_u32(*c)?;
        }
        Ok(())
    }

    /// NUL-terminated strings, one after another, as `compatible` is written.
    pub fn prop_strings(&mut self, name: &str, values: &[&str]) -> Result<(), FdtWriteError> {
        if self.depth == 0 || values.iter().any(|v| v.as_bytes().contains(&0)) {
            return Err(FdtWriteError::Malformed);
        }
        let name_off = self.string(name)?;
        let total: usize = values.iter().map(|v| v.len() + 1).sum();
        let len = u32::try_from(total).map_err(|_| FdtWriteError::NoSpace)?;
        self.put_u32(FDT_PROP)?;
        self.put_u32(len)?;
        self.put_u32(name_off)?;
        for v in values {
            self.put(v.as_bytes())?;
            self.put(&[0])?;
        }
        self.align()
    }
}
