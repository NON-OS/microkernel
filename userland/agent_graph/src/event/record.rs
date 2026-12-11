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

//! One record: its header, its body, and the link the next record names.

use alloc::vec::Vec;

use super::body::body;
use super::kind::Event;
use super::read::event;
use crate::hash::{digest, EVENT_CONTEXT};

/// seq u64, prev [32], kind u8, task u16, attempt u16, len u16.
pub const HEAD_LEN: usize = 8 + 32 + 1 + 2 + 2 + 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub seq: u64,
    pub prev: [u8; 32],
    /// The task index, or `graph::PROJECT`.
    pub task: u16,
    /// The attempt the event belongs to; 0 outside any attempt.
    pub attempt: u16,
    pub event: Event,
}

impl Record {
    pub fn bytes(&self) -> Vec<u8> {
        let b = body(&self.event);
        let mut out = Vec::with_capacity(HEAD_LEN + b.len());
        out.extend_from_slice(&self.seq.to_be_bytes());
        out.extend_from_slice(&self.prev);
        out.push(self.event.kind());
        out.extend_from_slice(&self.task.to_be_bytes());
        out.extend_from_slice(&self.attempt.to_be_bytes());
        // No body is longer than 1 + 255 bytes.
        out.extend_from_slice(&(b.len() as u16).to_be_bytes());
        out.extend_from_slice(&b);
        out
    }

    /// What the next record `prev` must be.
    pub fn link(&self) -> [u8; 32] {
        digest(&[EVENT_CONTEXT, &self.bytes()])
    }

    /// The record at the front of `bytes`, and how many bytes it took.
    pub fn read(bytes: &[u8]) -> Result<(Record, usize), &'static str> {
        let head = bytes.get(..HEAD_LEN).ok_or("a record is cut short in its header")?;
        let num = |at: usize| u16::from_be_bytes([head[at], head[at + 1]]);
        let mut seq = [0u8; 8];
        seq.copy_from_slice(&head[..8]);
        let mut prev = [0u8; 32];
        prev.copy_from_slice(&head[8..40]);
        let len = usize::from(num(45));
        let b = bytes.get(HEAD_LEN..HEAD_LEN + len).ok_or("a record is cut short in its body")?;
        let r = Record {
            seq: u64::from_be_bytes(seq),
            prev,
            task: num(41),
            attempt: num(43),
            event: event(head[40], b)?,
        };
        Ok((r, HEAD_LEN + len))
    }
}
