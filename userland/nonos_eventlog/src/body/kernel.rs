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
//! What the kernel reports: a call it refused, a capsule it started, a
//! capsule that ended. Producers read these by polling (`MkLogTail`,
//! `MkProcStat`, `MkAttestEntries`); the kernel pushes nothing.

use alloc::vec::Vec;

use super::flag::decode_flag;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// A system call the kernel refused, as its `[CAP-DENY]` or `[CAP-KILL]`
/// line names it. `syscall` is the number of the call, its four-byte tag.
/// `killed` is true when the call lay outside the capsule signed manifest
/// and ended it; otherwise it was answered EPERM and the capsule ran on.
/// `capsule` is the name the kernel gave, empty when the line named none
/// and no process with that pid was known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal<'a> {
    pub pid: u32,
    pub syscall: u64,
    pub killed: bool,
    pub capsule: &'a str,
}

/// A capsule the kernel loaded, with the measurement it verified and the
/// capability bits it granted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapsuleStart<'a> {
    pub pid: u32,
    pub caps: u64,
    pub measurement: [u8; 32],
    pub capsule: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapsuleExit {
    pub pid: u32,
    pub code: i32,
}

impl<'a> Refusal<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u32(self.pid).u64(self.syscall).u8(self.killed as u8).text(self.capsule);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<Refusal<'a>, LogError> {
        Ok(Refusal {
            pid: c.u32()?,
            syscall: c.u64()?,
            killed: decode_flag(c.u8()?)?,
            capsule: c.text()?,
        })
    }
}

impl<'a> CapsuleStart<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u32(self.pid).u64(self.caps).bytes(&self.measurement).text(self.capsule);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<CapsuleStart<'a>, LogError> {
        Ok(CapsuleStart {
            pid: c.u32()?,
            caps: c.u64()?,
            measurement: c.array()?,
            capsule: c.text()?,
        })
    }
}

impl CapsuleExit {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u32(self.pid).u32(self.code as u32);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<CapsuleExit, LogError> {
        Ok(CapsuleExit { pid: c.u32()?, code: c.u32()? as i32 })
    }
}
