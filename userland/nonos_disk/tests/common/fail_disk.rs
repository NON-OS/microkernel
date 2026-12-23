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

//! A disk that fails under an install: from a given write every request
//! times out, or one write lands and the driver still answers an error,
//! as a driver that gave up waiting would, or one write is answered done
//! and lost, as a disk with a bad sector or less room than it claims.

use nonos_disk::{BlockSink, SinkError};

use crate::mem_disk::MemDisk;

/// The status of a request the driver gave up on.
pub const TIMED_OUT: i32 = -110;

pub enum Fault {
    /// Every request from this write on times out.
    StallAt(usize),
    /// The n-th write to this sector lands and answers an error.
    LandsAt { lba: u64, nth: usize },
    /// The n-th write to this sector answers done and is lost.
    DropsAt { lba: u64, nth: usize },
    /// As `LandsAt`, and from then on no sector reads but that one.
    LandsRestGone { lba: u64, nth: usize },
}

pub struct FailDisk {
    pub disk: MemDisk,
    pub fault: Fault,
    pub writes: usize,
    hits: usize,
    // Once a `LandsRestGone` write has landed, the one sector that reads.
    only: Option<u64>,
}

impl FailDisk {
    pub fn new(disk: MemDisk, fault: Fault) -> FailDisk {
        FailDisk { disk, fault, writes: 0, hits: 0, only: None }
    }

    fn stalled(&self) -> bool {
        matches!(self.fault, Fault::StallAt(at) if self.writes >= at)
    }
}

impl BlockSink for FailDisk {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.disk.sectors)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        if self.stalled() {
            return Err(SinkError(TIMED_OUT));
        }
        self.writes += 1;
        let (at, nth, lands) = match self.fault {
            Fault::LandsAt { lba, nth } | Fault::LandsRestGone { lba, nth } => (lba, nth, true),
            Fault::DropsAt { lba, nth } => (lba, nth, false),
            Fault::StallAt(_) => (u64::MAX, 0, true),
        };
        self.hits += usize::from(at == lba);
        let hit = at == lba && self.hits == nth;
        if lands || !hit {
            self.disk.write_at(lba, data)?;
        }
        if hit && lands {
            let rest_gone = matches!(self.fault, Fault::LandsRestGone { .. });
            self.only = rest_gone.then_some(lba);
            return Err(SinkError(TIMED_OUT));
        }
        Ok(())
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        if self.stalled() || self.only.is_some_and(|only| only != lba) {
            return Err(SinkError(TIMED_OUT));
        }
        self.disk.read_at(lba, out)
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        if self.stalled() {
            return Err(SinkError(TIMED_OUT));
        }
        self.disk.flush()
    }
}
