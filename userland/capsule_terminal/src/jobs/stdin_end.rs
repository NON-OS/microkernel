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

//! Ending the input of a program (Ctrl+D on an empty line), after whatever is
//! queued before it. A program run through the Linux personality hears a
//! lone 0x04 as the end; any other gets the kernel end-of-input mark, a
//! zero-length MkProcInput, and its reads answer end of file from then on
//! until something more is written.

use alloc::vec::Vec;

use nonos_libc::mk_proc_input;

use super::{StdinQueue, EOT};

/// A kernel without the end-of-input mark refuses a zero-length write as
/// invalid; one with it answers ENOENT when the program has no inbox left.
const EINVAL: i64 = -22;
const ENOENT: i64 = -2;

impl StdinQueue {
    /// End the input after what is queued. False when it is already over
    /// (it came whole from a file) or the queue is full.
    pub fn end(&mut self) -> bool {
        match (self.sealed, self.hears_eot) {
            (true, _) => false,
            (false, true) => self.push(&[EOT]),
            (false, false) => {
                self.pending.push_back(Vec::new());
                true
            }
        }
    }
}

/// Hand `pid` the end-of-input mark. True when it was taken, or when it is
/// dropped because nothing could take it (a kernel without the mark, or a
/// program with no inbox left); false when the inbox is full (EBUSY) and
/// it should be tried again next tick.
pub(super) fn hand_end(pid: u32) -> bool {
    let rc = mk_proc_input(pid as u64, core::ptr::null(), 0);
    rc >= 0 || rc == EINVAL || rc == ENOENT
}
