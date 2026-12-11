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
//! Forking the city at a moment: a new log whose first record names the
//! parent, the last parent record kept and the chain of the parent just after
//! it. The clock of the fork starts at the moment of the fork; laid on those of the parent,
//! its records are moved on by the time of the parent there. Replaying a fork
//! checks the prefix of the parent against the chain the fork names before it
//! folds a record of the fork, so a fork cannot be laid on any other past.

use nonos_eventlog::{Event, Fork, LogError, LogHeader, LogReader, LogWriter};

use super::tape::Tape;
use crate::world::City;

/// Where a parent log stood after record `seq`: its chain, its time and
/// its header.
fn cut(parent: &[u8], seq: u64) -> Result<([u8; 32], u64, LogHeader), LogError> {
    let mut reader = LogReader::new(parent)?;
    let header = reader.header;
    while let Some(record) = reader.next() {
        let record = record?;
        if record.head.seq == seq {
            return Ok((reader.chain_so_far().bytes(), record.head.t_ms, header));
        }
    }
    Err(LogError::Truncated)
}

/// A new log forked from `parent` after its record `seq`, with its own id.
pub fn fork(parent: &[u8], seq: u64, log_id: [u8; 16]) -> Result<LogWriter, LogError> {
    let (chain, t, header) = cut(parent, seq)?;
    let start_ms = header.start_ms + t;
    let fork = Fork { parent: header.log_id, parent_seq: seq, parent_chain: chain };
    LogWriter::fork_from(LogHeader { log_id, start_ms }, fork)
}

/// The tape of a fork: `parent_tape` and `parent` are the log it was cut
/// from, checked against what the fork names, then the fork laid on it.
pub fn fork_tape(parent_tape: &Tape, parent: &[u8], forked: &[u8]) -> Result<Tape, LogError> {
    let mut reader = LogReader::new(forked)?;
    let header = reader.header;
    let first = reader.next().ok_or(LogError::Truncated)??;
    let Event::Fork(f) = first.event()? else { return Err(LogError::Misplaced) };
    let (chain, t, parent_header) = cut(parent, f.parent_seq)?;
    if parent_header.log_id != f.parent || chain != f.parent_chain {
        return Err(LogError::SealMismatch);
    }
    let base: City = parent_tape.at_record(parent, f.parent_seq);
    if header.start_ms.checked_sub(parent_header.start_ms) != Some(t) {
        return Err(LogError::BadValue);
    }
    let mut tape = Tape::new(base, parent_tape.shift() + t);
    tape.catch_up(forked)?;
    Ok(tape)
}
