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

//! Finishing a tree: its end token, the property names copied after it
//! and the header written in front.

use crate::fdt_write::{
    FdtWriteError, FdtWriter, FDT_END, HEADER_LEN, LAST_COMP_VERSION, MAGIC, RSVMAP_LEN, VERSION,
};

impl FdtWriter<'_> {
    /// Close the tree, copy the names after it and write the header. The
    /// the length of the tree, which the header also gives.
    pub fn finish(mut self) -> Result<usize, FdtWriteError> {
        if self.depth != 0 {
            return Err(FdtWriteError::Malformed);
        }
        self.put_u32(FDT_END)?;
        let struct_off = HEADER_LEN + RSVMAP_LEN;
        let struct_len = self.at - struct_off;
        let strings_off = self.at;
        let names_len = self.strings_len;
        let end = strings_off.checked_add(names_len).ok_or(FdtWriteError::NoSpace)?;
        if end > self.out.len() {
            return Err(FdtWriteError::NoSpace);
        }
        self.out[strings_off..end].copy_from_slice(&self.strings[..names_len]);
        let total = end;
        let header = [
            MAGIC,
            u32::try_from(total).map_err(|_| FdtWriteError::NoSpace)?,
            struct_off as u32,
            strings_off as u32,
            HEADER_LEN as u32,
            VERSION,
            LAST_COMP_VERSION,
            0,
            names_len as u32,
            struct_len as u32,
        ];
        for (i, v) in header.iter().enumerate() {
            self.out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        Ok(total)
    }
}
