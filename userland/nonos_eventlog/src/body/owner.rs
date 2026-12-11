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
//! What the approver decides at the town hall: permissions, sealed tests, and
//! the commands of Command play. A rewind is not a command here: it starts
//! a forked log (`Fork`).

use alloc::vec::Vec;

use super::byte_enum::byte_enum;
use super::flag::decode_flag;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

byte_enum!(
    CommandOp {
        /// Put `agent` on `task`.
        Assign = 0,
        /// Move the work of `task` under the path in `arg`.
        Rezone = 1,
        /// Set the rule named in `arg` (`name=value`).
        Law = 2,
        /// Stop `agent`; `task` is left open.
        Halt = 3,
    }
);

/// A capability grant changed for `subject`: `caps` are the bits granted
/// or withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permission<'a> {
    pub granted: bool,
    pub caps: u64,
    pub subject: &'a str,
}

/// The approver approved, or refused, the sealed suite whose bytes hash to
/// `digest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SealedApproval<'a> {
    pub approved: bool,
    pub digest: [u8; 32],
    pub suite: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command<'a> {
    pub op: CommandOp,
    pub agent: u16,
    pub task: u32,
    pub arg: &'a str,
}

impl<'a> Permission<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u8(self.granted as u8).u64(self.caps).text(self.subject);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<Permission<'a>, LogError> {
        Ok(Permission { granted: decode_flag(c.u8()?)?, caps: c.u64()?, subject: c.text()? })
    }
}

impl<'a> SealedApproval<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u8(self.approved as u8).bytes(&self.digest).text(self.suite);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<SealedApproval<'a>, LogError> {
        Ok(SealedApproval { approved: decode_flag(c.u8()?)?, digest: c.array()?, suite: c.text()? })
    }
}

impl<'a> Command<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u8(self.op as u8).u16(self.agent).u32(self.task).text(self.arg);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<Command<'a>, LogError> {
        Ok(Command {
            op: CommandOp::from_u8(c.u8()?)?,
            agent: c.u16()?,
            task: c.u32()?,
            arg: c.text()?,
        })
    }
}
