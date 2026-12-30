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
//! Appending to a log: each event gets the next sequence number and a time
//! no earlier than the record before, folds into the chain, and every
//! SEAL_EVERY records a seal closes the stretch.

use alloc::vec::Vec;

use crate::chain::Chain;
use crate::error::LogError;
use crate::event::Event;
use crate::header::LogHeader;
use crate::record::{RecordHead, RECORD_HEAD_LEN};

pub const SEAL_EVERY: u64 = 256;

pub struct LogWriter {
    pub(crate) bytes: Vec<u8>,
    pub(crate) chain: Chain,
    pub(crate) next_seq: u64,
    pub(crate) last_t: u64,
    pub(crate) since_seal: u64,
}

impl LogWriter {
    pub fn new(header: LogHeader) -> LogWriter {
        let mut bytes = Vec::new();
        header.encode(&mut bytes);
        let chain = Chain::start(&bytes);
        LogWriter { bytes, chain, next_seq: 0, last_t: 0, since_seal: 0 }
    }

    /// Appends one event at `t_ms` (raised to the time of the last record if it
    /// is earlier) and returns its sequence number. A seal or a fork is not
    /// the caller to write: the writer seals, and only `fork` starts a log
    /// with a fork.
    pub fn append(&mut self, t_ms: u64, event: &Event) -> Result<u64, LogError> {
        if matches!(event, Event::Seal(_) | Event::Fork(_)) {
            return Err(LogError::Misplaced);
        }
        let seq = self.push(t_ms, event)?;
        self.since_seal += 1;
        if self.since_seal == SEAL_EVERY {
            self.seal()?;
        }
        Ok(seq)
    }

    /// Writes a seal now, over every record so far.
    pub fn seal(&mut self) -> Result<u64, LogError> {
        let seal = Event::Seal(self.chain.bytes());
        let seq = self.push(self.last_t, &seal)?;
        self.since_seal = 0;
        Ok(seq)
    }

    /// A new log whose first record names the chain of this one at `seq`.
    pub fn fork_from(header: LogHeader, fork: crate::body::Fork) -> Result<LogWriter, LogError> {
        let mut w = LogWriter::new(header);
        w.push(0, &Event::Fork(fork))?;
        Ok(w)
    }

    fn push(&mut self, t_ms: u64, event: &Event) -> Result<u64, LogError> {
        let mut body = Vec::new();
        event.encode_body(&mut body)?;
        if body.len() > crate::MAX_BODY {
            return Err(LogError::BodyTooLong);
        }
        let t_ms = t_ms.max(self.last_t);
        let head = RecordHead {
            seq: self.next_seq,
            t_ms,
            kind: event.kind_number(),
            source: crate::kind::source_of(event.kind_number()).map_or(0, |s| s as u16),
            len: body.len() as u32,
        };
        let start = self.bytes.len();
        head.encode(&mut self.bytes);
        self.bytes.extend_from_slice(&body);
        debug_assert_eq!(self.bytes.len() - start, RECORD_HEAD_LEN + body.len());
        self.chain.fold(&self.bytes[start..]);
        self.next_seq += 1;
        self.last_t = t_ms;
        Ok(head.seq)
    }

    /// Bytes the log can take before its buffer has to grow.
    pub fn spare(&self) -> usize {
        self.bytes.capacity() - self.bytes.len()
    }

    /// Grows the buffer to take `more` bytes past what it holds, and no
    /// more: a writer that grows in steps of its own choosing, in place of
    /// the doubling a push past the end makes.
    pub fn reserve(&mut self, more: usize) {
        self.bytes.reserve_exact(more);
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn chain(&self) -> [u8; 32] {
        self.chain.bytes()
    }

    pub fn len(&self) -> u64 {
        self.next_seq
    }

    pub fn is_empty(&self) -> bool {
        self.next_seq == 0
    }
}
