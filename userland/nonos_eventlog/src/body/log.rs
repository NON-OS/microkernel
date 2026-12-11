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
//! The records of the log: the seal over the chain, and the fork a log may
//! start with.

use alloc::vec::Vec;

use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// The first record of a log forked from another: the id of the parent, the last
/// parent record the fork keeps, and the chain of the parent just after it.
/// Replaying a fork is replaying the parent through `parent_seq`, checked
/// against `parent_chain`, then this log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fork {
    pub parent: [u8; 16],
    pub parent_seq: u64,
    pub parent_chain: [u8; 32],
}

impl Fork {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).bytes(&self.parent).u64(self.parent_seq).bytes(&self.parent_chain);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<Fork, LogError> {
        Ok(Fork { parent: c.array()?, parent_seq: c.u64()?, parent_chain: c.array()? })
    }
}
