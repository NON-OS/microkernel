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

//! The check before every write of an install: the disk under it is the
//! one chosen. Until the install has written a sector only it writes, the
//! fingerprint read now must be the one scanned; from then on those
//! sectors must read back as written: the marker, then the first sector of
//! each GPT array and both headers (`session/tools.rs`). An update writes
//! none, and checks the fingerprint. All of them reading differently is
//! another disk, refused for good; some alone is a disk that lost what it
//! was given, a mismatch; a read that fails is its own error. What is
//! left: one write goes down after one check, in as many driver requests
//! as the driver needs.

use alloc::vec::Vec;

use super::print::{fingerprint, in_print};
use crate::sink::{BlockSink, SinkError, SECTOR_SIZE};

// No such device: the answer to every write once the disk changed.
pub(super) const ENXIO: i32 = -6;

pub(super) type Sector = [u8; SECTOR_SIZE];
type Tried = Option<(u64, u64)>;

pub(super) struct Witness {
    print: [u8; 32],
    total: u64,
    // Sectors only this install writes, with the bytes it writes there.
    pub(super) candidates: Vec<(u64, Sector)>,
    // Those of them now on the disk.
    pub(super) held: Vec<(u64, Sector)>,
    pub(super) changed: bool,
    // A held sector that read differently while others did not.
    pub(super) lost: Option<u64>,
    // The sectors of a write the driver failed: they may have landed.
    pub(super) tried: Tried,
    pub(super) written: u64,
}

enum Read {
    Same,
    Changed,
    Lost(u64),
}

impl Witness {
    pub(super) fn new(print: [u8; 32], total: u64) -> Witness {
        let (candidates, held) = (Vec::new(), Vec::new());
        let (changed, lost, tried) = (false, None, None);
        Witness { print, total, candidates, held, changed, lost, tried, written: 0 }
    }

    pub(super) fn check(&mut self, sink: &mut dyn BlockSink) -> Result<(), SinkError> {
        if self.changed {
            return Err(SinkError(ENXIO));
        }
        match self.read(sink, None)? {
            Read::Same => Ok(()),
            Read::Changed => {
                self.changed = true;
                Err(SinkError(ENXIO))
            }
            Read::Lost(lba) => {
                self.lost = Some(lba);
                Err(SinkError(ENXIO))
            }
        }
    }

    // After a step failed: a disk on which every sector held that reads,
    // past those a failed write may have landed on, reads differently is
    // another disk, a smaller one among them; a disk that reads none of
    // them, or that lost some alone, keeps the error it gave.
    pub(super) fn recheck(&mut self, sink: &mut dyn BlockSink) {
        let covered = self.tried.is_some_and(|t| in_print(self.total, t));
        if self.changed || (covered && self.held.is_empty()) {
            return;
        }
        self.changed = matches!(self.read(sink, Some(self.tried)), Ok(Read::Changed));
    }

    // `again` for the check after a failure: the sectors of the failed
    // write, if any, are left out, and so are those that do not read.
    fn read(&self, sink: &mut dyn BlockSink, again: Option<Tried>) -> Result<Read, SinkError> {
        if self.held.is_empty() {
            let same = fingerprint(sink, self.total)? == self.print;
            return Ok(if same { Read::Same } else { Read::Changed });
        }
        let mut now = [0u8; SECTOR_SIZE];
        let (mut read, mut off, mut first) = (0usize, 0usize, None);
        let tried = again.flatten();
        let landed = |at: &u64| tried.is_some_and(|(first, end)| (first..end).contains(at));
        for (lba, sector) in self.held.iter().filter(|(at, _)| !landed(at)) {
            match sink.read_at(*lba, &mut now) {
                Err(_) if again.is_some() => continue,
                answer => answer?,
            }
            read += 1;
            if now != *sector {
                off += 1;
                first = first.or(Some(*lba));
            }
        }
        Ok(match first {
            None => Read::Same,
            Some(_) if off == read => Read::Changed,
            Some(lba) => Read::Lost(lba),
        })
    }
}
