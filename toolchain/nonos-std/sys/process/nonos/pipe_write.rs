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

//! Writing to the stdin pipe of a child.

use crate::io::{self, IoSlice};

use super::calls::{pause, trap, EBUSY, N_MK_PROC_INPUT};
use super::limits::IN_CHUNK;
use super::output::output;
use super::pipe::{ChildPipe, PipeKind};
use super::process::alive;

impl ChildPipe {
    pub fn write(&self, data: &[u8]) -> io::Result<usize> {
        let PipeKind::Input { pid } = self.kind else {
            return Err(io::const_error!(
                io::ErrorKind::Unsupported,
                "the output of a child is read only"
            ));
        };
        if data.is_empty() {
            return Ok(0);
        }
        let n = data.len().min(IN_CHUNK);
        loop {
            let rc = trap(N_MK_PROC_INPUT, pid as u64, data.as_ptr() as u64, n as u64);
            if rc >= 0 {
                return Ok(n);
            }
            if rc != EBUSY {
                return Err(io::const_error!(
                    io::ErrorKind::BrokenPipe,
                    "the stdin of the child is gone"
                ));
            }
            if !alive(pid) {
                return Err(io::const_error!(io::ErrorKind::BrokenPipe, "the child has exited"));
            }
            pause();
        }
    }

    pub fn write_vectored(&self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        match bufs.iter().find(|b| !b.is_empty()) {
            Some(b) => self.write(b),
            None => Ok(0),
        }
    }

    pub fn is_write_vectored(&self) -> bool {
        false
    }
}
