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
//! Picking a log back up where it stopped: every record is checked again
//! before the writer will append after it.

use alloc::vec::Vec;

use crate::error::LogError;
use crate::event::Event;
use crate::reader::LogReader;
use crate::writer::LogWriter;

impl LogWriter {
    /// Continues a log read back from storage, after checking all of it.
    pub fn resume(bytes: Vec<u8>) -> Result<LogWriter, LogError> {
        let (mut next_seq, mut last_t, mut since_seal) = (0, 0, 0);
        let chain = {
            let mut reader = LogReader::new(&bytes)?;
            for record in reader.by_ref() {
                let record = record?;
                next_seq = record.head.seq + 1;
                last_t = record.head.t_ms;
                let sealed = matches!(record.event()?, Event::Seal(_));
                since_seal = if sealed { 0 } else { since_seal + 1 };
            }
            reader.chain_so_far()
        };
        Ok(LogWriter { bytes, chain, next_seq, last_t, since_seal })
    }
}
