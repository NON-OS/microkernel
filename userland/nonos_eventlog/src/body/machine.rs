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
//! A boxed program run as the box reported it, and the load of the machine.

use alloc::vec::Vec;

use super::flag::decode_flag;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// The kinds of action a box refuses, in the order its `[BOX]` report
/// lists them (capsule_linux `boxed/kind.rs`), BOX REPORT v2's ten. A
/// record of v1 holds the first nine.
pub const BOX_KINDS: usize = 10;
pub const BOX_KIND_NAMES: [&str; BOX_KINDS] = [
    "write", "network", "exec", "jit", "display", "models", "call", "barred", "unserved", "memory",
];

/// One `[BOX]` report: the policy hash of the box, how many of each kind of
/// action it refused, whether the program started, and its exit status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxRun<'a> {
    pub started: bool,
    pub exit: i32,
    pub refused: [u32; BOX_KINDS],
    pub policy: [u8; 32],
    pub preset: &'a str,
}

/// The load of the machine over one sampling interval, from the kernel process
/// table: the share of CPU time spent running, and what was resident.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputeLoad {
    pub busy_permille: u16,
    pub processes: u32,
    pub mem_kb: u64,
}

impl BoxRun<'_> {
    pub fn total(&self) -> u32 {
        self.refused.iter().fold(0u32, |a, n| a.saturating_add(*n))
    }
}

impl<'a> BoxRun<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u8(self.started as u8).u32(self.exit as u32);
        for n in self.refused {
            p.u32(n);
        }
        p.bytes(&self.policy).text(self.preset);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<BoxRun<'a>, LogError> {
        Self::decode_counts(c, BOX_KINDS)
    }

    /// A record of BOX REPORT v1 (kind `BoxRun`): nine counts, and no memory
    /// refusal, as v1 had no memory ceiling.
    pub fn decode_v1(c: &mut Cursor<'a>) -> Result<BoxRun<'a>, LogError> {
        Self::decode_counts(c, BOX_KINDS - 1)
    }

    fn decode_counts(c: &mut Cursor<'a>, kinds: usize) -> Result<BoxRun<'a>, LogError> {
        let started = decode_flag(c.u8()?)?;
        let exit = c.u32()? as i32;
        let mut refused = [0u32; BOX_KINDS];
        for n in refused.iter_mut().take(kinds) {
            *n = c.u32()?;
        }
        Ok(BoxRun { started, exit, refused, policy: c.array()?, preset: c.text()? })
    }
}

impl ComputeLoad {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u16(self.busy_permille).u32(self.processes).u64(self.mem_kb);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<ComputeLoad, LogError> {
        let load = ComputeLoad { busy_permille: c.u16()?, processes: c.u32()?, mem_kb: c.u64()? };
        if load.busy_permille > 1000 {
            return Err(LogError::BadValue);
        }
        Ok(load)
    }
}
