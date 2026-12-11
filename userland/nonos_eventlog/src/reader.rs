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
//! Reading a log back: the header, then each record in order, checked as it
//! comes. A record is yielded only once its sequence number, its time and,
//! for a seal, its hash have held; the first failure ends the walk.

use crate::chain::Chain;
use crate::error::LogError;
use crate::event::Event;
use crate::header::{LogHeader, HEADER_LEN};
use crate::record::{RecordHead, RECORD_HEAD_LEN};

#[derive(Debug, Clone, Copy)]
pub struct Record<'a> {
    pub head: RecordHead,
    pub body: &'a [u8],
}

impl<'a> Record<'a> {
    pub fn event(&self) -> Result<Event<'a>, LogError> {
        Event::decode(self.head.kind, self.body)
    }
}

pub struct LogReader<'a> {
    pub header: LogHeader,
    rest: &'a [u8],
    chain: Chain,
    next_seq: u64,
    last_t: u64,
    failed: bool,
}

impl<'a> LogReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<LogReader<'a>, LogError> {
        let header = LogHeader::decode(bytes)?;
        let chain = Chain::start(&bytes[..HEADER_LEN]);
        let rest = &bytes[HEADER_LEN..];
        Ok(LogReader { header, rest, chain, next_seq: 0, last_t: 0, failed: false })
    }

    /// The chain over every record yielded so far.
    pub fn chain_so_far(&self) -> Chain {
        self.chain
    }

    fn next_record(&mut self) -> Result<Record<'a>, LogError> {
        let head =
            RecordHead::decode(self.rest.get(..RECORD_HEAD_LEN).ok_or(LogError::Truncated)?)?;
        let len = head.len as usize;
        if len > crate::MAX_BODY {
            return Err(LogError::BodyTooLong);
        }
        let whole = self.rest.get(..RECORD_HEAD_LEN + len).ok_or(LogError::Truncated)?;
        if head.seq != self.next_seq {
            return Err(LogError::SeqGap);
        }
        if head.t_ms < self.last_t {
            return Err(LogError::TimeBackwards);
        }
        if head.source != crate::kind::source_of(head.kind).map_or(head.source, |s| s as u16) {
            return Err(LogError::BadValue);
        }
        let record = Record { head, body: &whole[RECORD_HEAD_LEN..] };
        match record.event()? {
            Event::Seal(hash) if hash != self.chain.bytes() => return Err(LogError::SealMismatch),
            Event::Seal(_) if head.t_ms != self.last_t => return Err(LogError::TimeBackwards),
            Event::Fork(_) if head.seq != 0 => return Err(LogError::Misplaced),
            _ => {}
        }
        self.chain.fold(whole);
        self.rest = &self.rest[whole.len()..];
        self.next_seq += 1;
        self.last_t = head.t_ms;
        Ok(record)
    }
}

impl<'a> Iterator for LogReader<'a> {
    type Item = Result<Record<'a>, LogError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.rest.is_empty() {
            return None;
        }
        let out = self.next_record();
        self.failed = out.is_err();
        Some(out)
    }
}
