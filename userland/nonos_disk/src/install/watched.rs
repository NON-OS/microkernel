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

//! The sink of the target as the session and the copy see it: every
//! write after the check of the witness (`witness.rs`), and counted.

use super::witness::{Witness, ENXIO};
use crate::sink::{BlockSink, SinkError, SECTOR_SIZE};

// The sink of the target as the session and the copy see it.
pub(super) struct Watched<'s> {
    pub(super) sink: &'s mut dyn BlockSink,
    pub(super) witness: &'s mut Witness,
}

impl BlockSink for Watched<'_> {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        self.sink.capacity_sectors()
    }

    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        self.witness.check(self.sink)?;
        if self.witness.would_blind(lba, data) {
            self.witness.changed = true;
            return Err(SinkError(ENXIO));
        }
        let end = lba.saturating_add((data.len() / SECTOR_SIZE) as u64);
        self.witness.tried = Some((lba, end));
        self.sink.write_at(lba, data)?;
        self.witness.tried = None;
        self.witness.written = self.witness.written.saturating_add(data.len() as u64);
        self.witness.note(lba, data);
        Ok(())
    }

    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        self.sink.read_at(lba, out)
    }

    fn flush(&mut self) -> Result<(), SinkError> {
        self.sink.flush()
    }
}
