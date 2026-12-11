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

pub(crate) const MAGIC: u32 = 0xd00d_feed;
pub(crate) const VERSION: u32 = 17;
pub(crate) const LAST_COMP_VERSION: u32 = 16;
pub(crate) const HEADER_LEN: usize = 40;
/// The memory reservation block: one terminating empty entry.
pub(crate) const RSVMAP_LEN: usize = 16;

const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
pub(crate) const FDT_PROP: u32 = 3;
pub(crate) const FDT_END: u32 = 9;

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
    pub(crate) out: &'b mut [u8],
    pub(crate) strings: &'b mut [u8],
    pub(crate) at: usize,
    pub(crate) strings_len: usize,
    pub(crate) depth: usize,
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

    pub(crate) fn put(&mut self, bytes: &[u8]) -> Result<(), FdtWriteError> {
        let end = self.at.checked_add(bytes.len()).ok_or(FdtWriteError::NoSpace)?;
        let dst = self.out.get_mut(self.at..end).ok_or(FdtWriteError::NoSpace)?;
        dst.copy_from_slice(bytes);
        self.at = end;
        Ok(())
    }

    pub(crate) fn put_u32(&mut self, v: u32) -> Result<(), FdtWriteError> {
        self.put(&v.to_be_bytes())
    }

    pub(crate) fn align(&mut self) -> Result<(), FdtWriteError> {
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
}
