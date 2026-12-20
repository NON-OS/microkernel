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

//! The 32-byte directory entries, one at a time. Long-name pieces are held
//! until the short entry they belong to; pieces out of order, short of the
//! count, or with another checksum are dropped and the short name stands,
//! as a long name left by a tool that knew no better must not misname a file.

use alloc::string::String;

use super::name::{checksum, long, short};
use crate::le::{u16_at, u32_at};

const ATTR_LONG: u8 = 0x0F;
const ATTR_LABEL: u8 = 0x08;
const ATTR_DIR: u8 = 0x10;
const DELETED: u8 = 0xE5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    /// The first cluster; 0 for an empty file, and for the root.
    pub first: u32,
    pub size: u32,
}

pub(super) enum Step {
    End,
    Skip,
    Entry(Entry),
}

/// The long name being gathered, up to the 20 pieces a 255-unit name needs.
#[derive(Default)]
pub(super) struct Pieces {
    parts: [[u16; 13]; 20],
    have: u32,
    count: usize,
    sum: u8,
}

impl Pieces {
    fn take(&mut self, raw: &[u8]) {
        let ord = (raw[0] & 0x1F) as usize;
        if raw[0] & 0x40 != 0 {
            *self = Pieces { count: ord, sum: raw[13], ..Pieces::default() };
        }
        if ord == 0 || ord > self.count || ord > 20 || raw[13] != self.sum {
            *self = Pieces::default();
            return;
        }
        let at = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];
        for (i, &o) in at.iter().enumerate() {
            self.parts[ord - 1][i] = u16_at(raw, o);
        }
        self.have |= 1 << (ord - 1);
    }

    fn name_for(&mut self, raw: &[u8]) -> String {
        let whole = self.count > 0 && self.have == (1u32 << self.count) - 1;
        let name = match whole && self.sum == checksum(raw) {
            true => long(&self.parts[..self.count]),
            false => None,
        };
        *self = Pieces::default();
        name.unwrap_or_else(|| short(raw))
    }
}

/// One raw entry of a directory of width `wide` (FAT32 keeps the high half
/// of the first cluster; FAT12 and FAT16 leave it zero).
pub(super) fn step(p: &mut Pieces, raw: &[u8], wide: bool) -> Step {
    match raw[0] {
        0 => return Step::End,
        DELETED => {
            *p = Pieces::default();
            return Step::Skip;
        }
        _ => {}
    }
    let attr = raw[11];
    if attr & 0x3F == ATTR_LONG {
        p.take(raw);
        return Step::Skip;
    }
    if attr & ATTR_LABEL != 0 || raw[0] == b'.' {
        *p = Pieces::default();
        return Step::Skip;
    }
    let high = if wide { (u16_at(raw, 20) as u32) << 16 } else { 0 };
    Step::Entry(Entry {
        name: p.name_for(raw),
        dir: attr & ATTR_DIR != 0,
        first: high | u16_at(raw, 26) as u32,
        size: u32_at(raw, 28),
    })
}
