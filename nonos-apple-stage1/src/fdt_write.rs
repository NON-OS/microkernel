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

//! Writing a flattened device tree (Devicetree Specification v0.4, chapter
//! 5) into a fixed buffer: the tree the first stage hands the NONOS kernel
//! in place of those of Apple.
//!
//! The structure block is written as nodes and properties come, and the
//! property names are gathered in a second, caller-supplied buffer, then
//! copied after it when the tree is finished. Nothing allocates, and a tree
//! too large for either buffer is refused, never cut short.

const MAGIC: u32 = 0xd00d_feed;
const VERSION: u32 = 17;
const LAST_COMP_VERSION: u32 = 16;
const HEADER_LEN: usize = 40;
/// The memory reservation block: one terminating empty entry.
const RSVMAP_LEN: usize = 16;

const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_END: u32 = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FdtWriteError {
    /// The tree does not fit the buffer given for it.
    NoSpace,
    /// The property names do not fit the buffer given for them.
    NoStringSpace,
    /// A name holds a NUL, an end without a begin, or a finish with a node
    /// still open.
    Malformed,
}

pub struct FdtWriter<'b> {
    out: &'b mut [u8],
    strings: &'b mut [u8],
    at: usize,
    strings_len: usize,
    depth: usize,
}

impl<'b> FdtWriter<'b> {
    /// A writer filling `out`, gathering property names in `strings`.
    pub fn new(out: &'b mut [u8], strings: &'b mut [u8]) -> Result<Self, FdtWriteError> {
        if out.len() < HEADER_LEN + RSVMAP_LEN {
            return Err(FdtWriteError::NoSpace);
        }
        out[..HEADER_LEN + RSVMAP_LEN].fill(0);
        Ok(Self { out, strings, at: HEADER_LEN + RSVMAP_LEN, strings_len: 0, depth: 0 })
    }

    fn put(&mut self, bytes: &[u8]) -> Result<(), FdtWriteError> {
        let end = self.at.checked_add(bytes.len()).ok_or(FdtWriteError::NoSpace)?;
        let dst = self.out.get_mut(self.at..end).ok_or(FdtWriteError::NoSpace)?;
        dst.copy_from_slice(bytes);
        self.at = end;
        Ok(())
    }

    fn put_u32(&mut self, v: u32) -> Result<(), FdtWriteError> {
        self.put(&v.to_be_bytes())
    }

    fn align(&mut self) -> Result<(), FdtWriteError> {
        while !self.at.is_multiple_of(4) {
            self.put(&[0])?;
        }
        Ok(())
    }

    /// Open a node; the name of the root is empty.
    pub fn begin_node(&mut self, name: &str) -> Result<(), FdtWriteError> {
        if name.as_bytes().contains(&0) {
            return Err(FdtWriteError::Malformed);
        }
        self.put_u32(FDT_BEGIN_NODE)?;
        self.put(name.as_bytes())?;
        self.put(&[0])?;
        self.align()?;
        self.depth += 1;
        Ok(())
    }

    pub fn end_node(&mut self) -> Result<(), FdtWriteError> {
        if self.depth == 0 {
            return Err(FdtWriteError::Malformed);
        }
        self.depth -= 1;
        self.put_u32(FDT_END_NODE)
    }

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
