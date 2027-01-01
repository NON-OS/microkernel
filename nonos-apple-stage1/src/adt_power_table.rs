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

//! The `devices` table of the power manager (`/arm-io/pmgr`), as m1n1 reads
//! it (src/pmgr.c and proxyclient/m1n1/adt.py, AsahiLinux/m1n1 at e7183b6;
//! none of its code is used): 48 bytes an entry, little-endian. Byte 0 holds
//! flags, byte 3 a short id, bytes 4 to 7 two parent ids, byte 10 the register
//! in units of 8 bytes, byte 11 its block, bytes 16 to 19 an offset of 24 bits
//! and a group in the top 8, bytes 26 and 27 a long id, bytes 32 to 47 a name.
//!
//! A table numbers its entries by the short id when its first two differ
//! there, else by the long one, and its parents are as wide. The block is an
//! index into `ps-regs`, or the group into `ps-groups` where there is no
//! `ps-regs`; both hold three words an entry, the first naming a window of the
//! node and the second an offset in it.

use crate::adt::{u32_at, Adt, Lineage};
use crate::adt_power::PowerError;

const ENTRY: usize = 48;
const BLOCK: usize = 12;
/// An entry with no register of its own.
const NO_REGISTER: u8 = 0x10;

pub struct Table<'a> {
    node: Lineage<'a, 8>,
    devices: &'a [u8],
    blocks: &'a [u8],
    grouped: bool,
    short: bool,
}

/// One entry: its parents by id (zero: none) and where its register is.
pub struct Entry {
    pub parents: [u16; 2],
    pub reg: Option<u64>,
    pub name: [u8; 16],
}

fn u16_at(e: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([e[at], e[at + 1]])
}

impl<'a> Table<'a> {
    /// The table, or why it cannot be read.
    pub fn of(adt: &Adt<'a>) -> Result<Self, PowerError> {
        let node = Lineage::of(adt, "/arm-io/pmgr").ok_or(PowerError::BadTable)?;
        let full = |name| node.node().prop(name).filter(|v| !v.is_empty());
        let devices = full("devices").ok_or(PowerError::BadTable)?;
        let (blocks, grouped) = match full("ps-regs") {
            Some(v) => (v, false),
            None => (full("ps-groups").ok_or(PowerError::BadTable)?, true),
        };
        if !devices.len().is_multiple_of(ENTRY) || !blocks.len().is_multiple_of(BLOCK) {
            return Err(PowerError::BadTable);
        }
        let mut first = devices.chunks_exact(ENTRY).map(|e| e[3]);
        let short = matches!((first.next(), first.next()), (Some(a), Some(b)) if a != b);
        Ok(Self { node, devices, blocks, grouped, short })
    }

    fn id(&self, e: &[u8]) -> u16 {
        if self.short {
            u16::from(e[3])
        } else {
            u16_at(e, 26)
        }
    }

    /// The one entry numbered `id`; two of them name no domain.
    pub fn entry(&self, id: u16) -> Result<Entry, PowerError> {
        let mut with = self.devices.chunks_exact(ENTRY).filter(|e| self.id(e) == id);
        let e = with.next().ok_or(PowerError::NoDomain)?;
        if id == 0 || with.next().is_some() {
            return Err(PowerError::NoDomain);
        }
        let parents = if self.short {
            [u16::from(e[4]), u16::from(e[5])]
        } else {
            [u16_at(e, 4), u16_at(e, 6)]
        };
        let reg = if e[0] & NO_REGISTER == 0 { Some(self.register(e)?) } else { None };
        let mut name = [0; 16];
        name.copy_from_slice(&e[32..48]);
        Ok(Entry { parents, reg, name })
    }

    /// The address of the register of `e`, inside the window its block names.
    fn register(&self, e: &[u8]) -> Result<u64, PowerError> {
        let word = u32_at(e, 16).map_err(|_| PowerError::BadTable)?;
        let (block, offset) = if self.grouped {
            ((word >> 24) as usize, u64::from(word & 0xff_ffff))
        } else {
            (usize::from(e[11]), u64::from(e[10]) * 8)
        };
        let b = self.blocks.chunks_exact(BLOCK).nth(block).ok_or(PowerError::Register)?;
        let (Ok(window), Ok(start)) = (u32_at(b, 0), u32_at(b, 4)) else {
            return Err(PowerError::BadTable);
        };
        let (base, size) = self.node.reg(window as usize).map_err(|_| PowerError::Register)?;
        let at = u64::from(start) + offset;
        if at + 4 > size {
            return Err(PowerError::Register);
        }
        base.checked_add(at).filter(|a| a % 4 == 0).ok_or(PowerError::Register)
    }
}
