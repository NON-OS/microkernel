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
//! Visits, read-only both ways. The host answers an ask with the parts of
//! its log from the offset asked, a bounded run of them per ask, or a
//! refusal when its owner keeps the log closed. The visitor lays parts in
//! order, holds a bounded few that arrive early (the mixnet reorders), and
//! trusts only what the seals of the log prove: that prefix is the city it
//! draws.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use nonos_eventlog::{Checker, LogError};

use crate::frame::{Body, Frame, PART_MAX};

/// The parts sent for one ask, and the early parts a visitor holds.
pub const PARTS_PER_ASK: usize = 32;
pub const HELD_MAX: usize = 64;

/// The answer of the host to an ask for `log` from `offset`.
pub fn answer(log_id: [u8; 16], log: &[u8], offset: u64, open: bool, request: u32) -> Vec<Frame> {
    if !open {
        return alloc::vec![Frame { request, body: Body::VisitRefused { log_id } }];
    }
    let total = log.len() as u64;
    let from = (offset as usize).min(log.len());
    log[from..]
        .chunks(PART_MAX)
        .take(PARTS_PER_ASK)
        .enumerate()
        .map(|(i, data)| {
            let offset = (from + i * PART_MAX) as u64;
            Frame { request, body: Body::VisitPart { log_id, offset, total, data: data.to_vec() } }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visit {
    pub log_id: [u8; 16],
    pub bytes: Vec<u8>,
    pub total: u64,
    held: BTreeMap<u64, Vec<u8>>,
    checker: Checker,
}

impl Visit {
    pub fn new(log_id: [u8; 16]) -> Visit {
        Visit {
            log_id,
            bytes: Vec::new(),
            total: 0,
            held: BTreeMap::new(),
            checker: Checker::new(),
        }
    }

    /// Takes one part. A part for another log, behind what is laid, or past
    /// the held bound is dropped; one ahead is held until its gap fills.
    pub fn take(
        &mut self,
        log_id: [u8; 16],
        offset: u64,
        total: u64,
        data: &[u8],
    ) -> Result<(), LogError> {
        if log_id != self.log_id || offset < self.bytes.len() as u64 {
            return Ok(());
        }
        self.total = self.total.max(total);
        if offset > self.bytes.len() as u64 {
            if self.held.len() < HELD_MAX {
                self.held.insert(offset, data.to_vec());
            }
            return Ok(());
        }
        self.bytes.extend_from_slice(data);
        while let Some(next) = self.held.remove(&(self.bytes.len() as u64)) {
            self.bytes.extend_from_slice(&next);
        }
        let laid = self.bytes.len() as u64;
        self.held.retain(|at, _| *at > laid);
        self.checker.feed(&self.bytes).map(|_| ())
    }

    /// Where the next ask starts.
    pub fn wanted(&self) -> u64 {
        self.bytes.len() as u64
    }

    pub fn complete(&self) -> bool {
        self.total > 0 && self.bytes.len() as u64 >= self.total
    }

    /// The proven prefix: what the visitor may draw.
    pub fn proven(&self) -> &[u8] {
        &self.bytes[..self.checker.proven().0]
    }

    /// The records the proven prefix holds.
    pub fn proven_records(&self) -> u64 {
        self.checker.proven().1
    }
}
