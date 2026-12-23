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

//! The target of a tools copy: a disk in memory that logs each transfer
//! and flush, and can be cut off before a given write, as power lost
//! there would leave it, or hand back one flipped byte on a read.

use nonos_disk::{BlockSink, SinkError, SECTOR_SIZE};

use super::mem_disk::MemDisk;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Write(u64, usize),
    Read(u64, usize),
    Flush,
}

pub struct Target {
    pub disk: MemDisk,
    pub ops: Vec<Op>,
    /// Writes taken before every later one is refused.
    pub writes_left: Option<usize>,
    /// A sector whose first byte every read hands back flipped.
    pub corrupt: Option<u64>,
    /// Flushes taken before every later one is refused.
    pub flushes_left: Option<usize>,
}

impl Target {
    pub fn new(sectors: u64) -> Target {
        Target {
            disk: MemDisk::new(sectors),
            ops: Vec::new(),
            writes_left: None,
            corrupt: None,
            flushes_left: None,
        }
    }

    pub fn writes(&self) -> Vec<(u64, usize)> {
        self.ops
            .iter()
            .filter_map(|o| match o {
                Op::Write(l, n) => Some((*l, *n)),
                _ => None,
            })
            .collect()
    }
}

impl BlockSink for Target {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.disk.sectors)
    }

    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        if let Some(left) = self.writes_left.as_mut() {
            if *left == 0 {
                return Err(SinkError(-5));
            }
            *left -= 1;
        }
        self.ops.push(Op::Write(lba, data.len()));
        self.disk.write_at(lba, data)
    }

    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        self.ops.push(Op::Read(lba, out.len()));
        self.disk.read_at(lba, out)?;
        let sectors = (out.len() / SECTOR_SIZE) as u64;
        if let Some(bad) = self.corrupt.filter(|&c| c >= lba && c < lba + sectors) {
            out[(bad - lba) as usize * SECTOR_SIZE] ^= 0xFF;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), SinkError> {
        if let Some(left) = self.flushes_left.as_mut() {
            if *left == 0 {
                return Err(SinkError(-5));
            }
            *left -= 1;
        }
        self.ops.push(Op::Flush);
        Ok(())
    }
}
