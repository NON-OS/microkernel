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

//! What `MkJob` may do, decided from its arguments and a few facts about
//! the caller and the target, with no kernel state touched. Kept apart from
//! the call (`job.rs`) and free of kernel dependencies, so a host proof can
//! run it and the extraction can prove it never fails and refuses exactly
//! as this table says (docs/kernel/job-control-stop.md):
//!
//! | case                                          | answer         |
//! |-----------------------------------------------|----------------|
//! | `pid` wider than 32 bits                      | `ERRNO_INVAL`  |
//! | `op` neither 1 (stop) nor 2 (continue)        | `ERRNO_INVAL`  |
//! | no caller (kernel context)                    | `ERRNO_PERM`   |
//! | the target is not the caller's child: it never existed, was reaped, or is another's | `ERRNO_PERM` |
//! | the target is in the caller's own thread group | `ERRNO_PERM`  |
//! | the target is a foreign guest's thread        | `ERRNO_PERM`   |
//! | the target is the caller's child and has ended | `0`, nothing done |
//! | otherwise                                     | stop or continue |
//!
//! The argument checks look at nothing but the arguments, so they say
//! nothing about which pids exist. After them the parent check comes first,
//! and every pid that is not the caller's child gets the same answer.

use super::errnos::{ERRNO_INVAL, ERRNO_PERM};

/// Stop the target's thread group.
pub const OP_STOP: u64 = 1;
/// Continue the target's thread group.
pub const OP_CONTINUE: u64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Stop,
    Continue,
}

/// What the call goes on to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Stop {
        tgid: u32,
    },
    Continue {
        tgid: u32,
    },
    /// The target is the caller's own child but has ended: answer 0.
    Nothing,
}

/// What the kernel knows of the target, read by the call for the pid that
/// `decode` returned. `parent` is `None` when the pid is not in the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts {
    pub caller_tgid: u32,
    pub parent: Option<u32>,
    pub target_tgid: u32,
    pub foreign: bool,
    pub ended: bool,
}

/// The arguments as the call reads them, or `ERRNO_INVAL`.
pub fn decode(pid: u64, op: u64) -> Result<(u32, Op), i64> {
    let pid = u32::try_from(pid).map_err(|_| ERRNO_INVAL)?;
    let op = match op {
        OP_STOP => Op::Stop,
        OP_CONTINUE => Op::Continue,
        _ => return Err(ERRNO_INVAL),
    };
    Ok((pid, op))
}

/// Whether `caller` may do `op` to `pid`, given what the kernel knows.
pub fn authorize(caller: u32, op: Op, facts: Facts) -> Result<Act, i64> {
    if caller == 0 {
        return Err(ERRNO_PERM);
    }
    if facts.parent != Some(caller) {
        return Err(ERRNO_PERM);
    }
    if facts.target_tgid == 0 || facts.target_tgid == facts.caller_tgid {
        return Err(ERRNO_PERM);
    }
    if facts.foreign {
        return Err(ERRNO_PERM);
    }
    if facts.ended {
        return Ok(Act::Nothing);
    }
    Ok(match op {
        Op::Stop => Act::Stop { tgid: facts.target_tgid },
        Op::Continue => Act::Continue { tgid: facts.target_tgid },
    })
}
