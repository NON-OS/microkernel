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
//! Checking a log that arrives a piece at a time, as the log of one city does
//! when another visits it: each call reads on from where the last stopped,
//! with every check a reader makes, and says how far the log is proven,
//! that is, through its last seal. Bytes past the last seal are held but
//! not yet trusted; a log that fails a check stays failed.

use crate::chain::Chain;
use crate::error::LogError;
use crate::event::Event;
use crate::header::{LogHeader, HEADER_LEN};
use crate::record::{RecordHead, RECORD_HEAD_LEN};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Checker {
    chain: Option<Chain>,
    next_seq: u64,
    last_t: u64,
    offset: usize,
    /// The bytes and the records proven by the last seal.
    proven: (usize, u64),
    failed: Option<LogError>,
}

impl Checker {
    pub fn new() -> Checker {
        Checker::default()
    }

    /// The length of the prefix of `log` its seals prove, and how many
    /// records that is.
    pub fn proven(&self) -> (usize, u64) {
        self.proven
    }

    /// Reads `log`, which is the log given last time grown by more bytes,
    /// as far as whole records go.
    pub fn feed(&mut self, log: &[u8]) -> Result<(usize, u64), LogError> {
        if let Some(e) = self.failed {
            return Err(e);
        }
        let out = self.walk(log);
        if let Err(e) = out {
            self.failed = Some(e);
        }
        out.map(|_| self.proven)
    }

    fn walk(&mut self, log: &[u8]) -> Result<(), LogError> {
        let chain = match self.chain {
            Some(c) => c,
            None if log.len() < HEADER_LEN => return Ok(()),
            None => {
                LogHeader::decode(log)?;
                self.offset = HEADER_LEN;
                Chain::start(&log[..HEADER_LEN])
            }
        };
        let mut chain = chain;
        while let Some(head_bytes) = log.get(self.offset..self.offset + RECORD_HEAD_LEN) {
            let head = RecordHead::decode(head_bytes)?;
            let end = self.offset + RECORD_HEAD_LEN + head.len as usize;
            if head.len as usize > crate::MAX_BODY {
                return Err(LogError::BodyTooLong);
            }
            let Some(whole) = log.get(self.offset..end) else { break };
            if head.seq != self.next_seq {
                return Err(LogError::SeqGap);
            }
            if head.t_ms < self.last_t {
                return Err(LogError::TimeBackwards);
            }
            if head.source != crate::kind::source_of(head.kind).map_or(head.source, |s| s as u16) {
                return Err(LogError::BadValue);
            }
            match Event::decode(head.kind, &whole[RECORD_HEAD_LEN..])? {
                Event::Seal(hash) if hash != chain.bytes() => return Err(LogError::SealMismatch),
                Event::Seal(_) if head.t_ms != self.last_t => return Err(LogError::TimeBackwards),
                Event::Seal(_) => self.proven = (end, head.seq + 1),
                Event::Fork(_) if head.seq != 0 => return Err(LogError::Misplaced),
                _ => {}
            }
            chain.fold(whole);
            self.offset = end;
            self.next_seq += 1;
            self.last_t = head.t_ms;
        }
        self.chain = Some(chain);
        Ok(())
    }
}
