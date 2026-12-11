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
//! A test suite run, and a build that finished.

use alloc::vec::Vec;

use super::flag::decode_flag;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

/// One run of one suite. `sealed` marks a suite the approver approved and the
/// builder cannot read or change, whose verdict is that of the task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestRun<'a> {
    pub task: u32,
    pub passed: u32,
    pub failed: u32,
    pub ignored: u32,
    pub duration_ms: u32,
    pub sealed: bool,
    pub suite: &'a str,
}

/// A suite sealed for a task graph and awaiting the approver: `digest` is the
/// hash the approval covers (the agents' seal root), so an approval names
/// exactly these tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestSealed<'a> {
    pub digest: [u8; 32],
    pub suite: &'a str,
}

impl<'a> TestSealed<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).bytes(&self.digest).text(self.suite);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<TestSealed<'a>, LogError> {
        Ok(TestSealed { digest: c.array()?, suite: c.text()? })
    }
}

/// A build that ended. `artifact` is the SHA-256 of what it produced and
/// `receipt` the SHA-256 of the signed receipt over it; both are zero when
/// `ok` is false and nothing was produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildDone<'a> {
    pub task: u32,
    pub ok: bool,
    pub duration_ms: u32,
    pub artifact: [u8; 32],
    pub receipt: [u8; 32],
    pub target: &'a str,
}

impl<'a> TestRun<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u32(self.task).u32(self.passed).u32(self.failed).u32(self.ignored);
        p.u32(self.duration_ms).u8(self.sealed as u8).text(self.suite);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<TestRun<'a>, LogError> {
        Ok(TestRun {
            task: c.u32()?,
            passed: c.u32()?,
            failed: c.u32()?,
            ignored: c.u32()?,
            duration_ms: c.u32()?,
            sealed: decode_flag(c.u8()?)?,
            suite: c.text()?,
        })
    }
}

impl<'a> BuildDone<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u32(self.task).u8(self.ok as u8).u32(self.duration_ms);
        p.bytes(&self.artifact).bytes(&self.receipt).text(self.target);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<BuildDone<'a>, LogError> {
        Ok(BuildDone {
            task: c.u32()?,
            ok: decode_flag(c.u8()?)?,
            duration_ms: c.u32()?,
            artifact: c.array()?,
            receipt: c.array()?,
            target: c.text()?,
        })
    }
}
