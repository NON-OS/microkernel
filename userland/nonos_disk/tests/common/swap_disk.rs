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

//! A disk that is swapped for another after a given count of writes, as
//! a person pulling one removable disk and putting another in its place
//! would leave the driver: every request from then on reaches the other.

use nonos_disk::{BlockSink, SinkError};

use crate::mem_disk::MemDisk;

pub struct SwapDisk {
    pub a: MemDisk,
    pub b: MemDisk,
    /// Writes `a` takes before the swap.
    pub after: usize,
    /// Writes taken so far, by either.
    pub writes: usize,
    /// Set once the install has started: the scan and the plan saw `a`.
    pub armed: bool,
    /// The swap comes inside the write after `after`, which fails, as the
    /// driver of a disk pulled mid-request answers; `pulled` once it has.
    pub fail_first: bool,
    pub pulled: bool,
}

impl SwapDisk {
    pub fn new(a: MemDisk, b: MemDisk, after: usize) -> SwapDisk {
        SwapDisk { a, b, after, writes: 0, armed: false, fail_first: false, pulled: false }
    }

    fn now(&mut self) -> &mut MemDisk {
        let swapped = self.armed && self.writes >= self.after && !self.fail_first;
        if swapped || self.pulled {
            &mut self.b
        } else {
            &mut self.a
        }
    }
}

impl BlockSink for SwapDisk {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.a.sectors)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        if self.fail_first && self.armed && self.writes >= self.after && !self.pulled {
            self.pulled = true;
            return Err(SinkError(-5));
        }
        self.now().write_at(lba, data)?;
        self.writes += 1;
        Ok(())
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        self.now().read_at(lba, out)
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        self.now().flush()
    }
}
