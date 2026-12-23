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

//! A target that fails one request of a tools copy and takes every other,
//! as a disk with one bad moment does: the n-th write lands and answers an
//! error, is lost and answers one, or is lost and answers done; the n-th
//! flush or read fails.

use nonos_disk::{BlockSink, SinkError, SECTOR_SIZE};

use super::mem_disk::MemDisk;

const EIO: i32 = -5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    WriteLands(usize),
    WriteLost(usize),
    WriteDropped(usize),
    Flush(usize),
    Read(usize),
}

pub struct FaultDisk {
    pub disk: MemDisk,
    pub fault: Option<Fault>,
    /// Writes, flushes and reads asked so far.
    pub counts: [usize; 3],
    /// Every write asked, as its first sector and its sector count.
    pub writes: Vec<(u64, u64)>,
}

impl FaultDisk {
    pub fn new(disk: MemDisk, fault: Option<Fault>) -> FaultDisk {
        FaultDisk { disk, fault, counts: [0; 3], writes: Vec::new() }
    }

    // Counts a request of `kind` and says whether it is the one to fail.
    fn hit(&mut self, kind: usize, at: Option<usize>) -> bool {
        let n = self.counts[kind];
        self.counts[kind] += 1;
        at == Some(n)
    }
}

impl BlockSink for FaultDisk {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.disk.sectors)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        let (at, lands, answers) = match self.fault {
            Some(Fault::WriteLands(n)) => (Some(n), true, false),
            Some(Fault::WriteLost(n)) => (Some(n), false, false),
            Some(Fault::WriteDropped(n)) => (Some(n), false, true),
            _ => (None, true, true),
        };
        let hit = self.hit(0, at);
        self.writes.push((lba, (data.len() / SECTOR_SIZE) as u64));
        if !hit || lands {
            self.disk.write_at(lba, data)?;
        }
        match hit && !answers {
            true => Err(SinkError(EIO)),
            false => Ok(()),
        }
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        let at = match self.fault {
            Some(Fault::Read(n)) => Some(n),
            _ => None,
        };
        if self.hit(2, at) {
            return Err(SinkError(EIO));
        }
        self.disk.read_at(lba, out)
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        let at = match self.fault {
            Some(Fault::Flush(n)) => Some(n),
            _ => None,
        };
        if self.hit(1, at) {
            return Err(SinkError(EIO));
        }
        Ok(())
    }
}
