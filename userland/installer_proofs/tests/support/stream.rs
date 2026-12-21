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
//! A host stand-in for `VfsStream` of `nonos_app_skeleton` (stream.rs): the
//! file as the `read_file` stand-in hands it whole at the open, then read
//! back at most a vfs chunk per call, a short read at its end.

use std::cell::RefCell;

use crate::clients::vfs::read_file;

thread_local! {
    static FAILING: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

/// Every read of a stream opened on `path` fails, as a vfs that stops
/// answering mid-file.
pub fn fail_reads(path: &[u8]) {
    FAILING.with(|f| f.borrow_mut().push(path.to_vec()));
}

pub fn reset() {
    FAILING.with(|f| f.borrow_mut().clear());
}

pub struct VfsStream {
    data: Vec<u8>,
    at: usize,
    failing: bool,
}

impl VfsStream {
    /// The file at `path`, as the vfs opens it.
    ///
    /// # Errors
    ///
    /// The errors of `read_file`: a bad path, or no file there.
    pub fn open(owner_pid: u32, path: &[u8]) -> Result<Self, &'static str> {
        let failing = FAILING.with(|f| f.borrow().iter().any(|p| p == path));
        read_file(owner_pid, path, u32::MAX).map(|data| VfsStream { data, at: 0, failing })
    }

    /// At most `want` bytes and one chunk of 64 KiB appended to `out`; 0 at the end.
    ///
    /// # Errors
    ///
    /// A read of a stream `fail_reads` named.
    pub fn read_into(&mut self, want: u32, out: &mut Vec<u8>) -> Result<usize, &'static str> {
        if self.failing {
            return Err("vfs read failed");
        }
        let left = self.data.len() - self.at;
        let n = (want as usize).min(64 * 1024).min(left);
        out.extend_from_slice(&self.data[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}
