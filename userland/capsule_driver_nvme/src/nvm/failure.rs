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

//! What a failed I/O command answers its client. A bare I/O error told an
//! installer on real hardware nothing; the controller's own status, or the
//! fact that the command never completed, tells which part of the path
//! refused it.

use core::ptr::read_volatile;

use super::queue::IoQueue;
use crate::admin::Completion;
use crate::error::NvmeError;
use crate::protocol::{device_status, E_IO, E_NODEV, E_TIMEDOUT};

impl IoQueue {
    /// The reply status for `e`, the error a transfer, flush or settle just
    /// returned.
    pub fn failure_status(&self, e: NvmeError) -> i32 {
        match e {
            NvmeError::ControllerTimeout if self.gone => gone(),
            NvmeError::ControllerTimeout => gave_up(),
            NvmeError::ClockFailed => E_TIMEDOUT,
            NvmeError::AdminCommandFailed => {
                let c = self.last();
                device_status(c.status_code_type(), c.status_code())
            }
            _ => E_IO,
        }
    }

    /// Whether the last completion said Invalid Namespace or Format
    /// (generic status 0Bh): the namespace this queue serves was deleted or
    /// formatted away under it, and no command to it will succeed again.
    pub fn namespace_lost(&self) -> bool {
        let c = self.last();
        c.status_code_type() == 0 && c.status_code() == INVALID_NAMESPACE
    }

    /// Whether the last completion said LBA Out of Range (generic status
    /// 80h): a block past the namespace's end, as one that shrank has.
    pub fn lba_out_of_range(&self) -> bool {
        let c = self.last();
        c.status_code_type() == 0 && c.status_code() == LBA_OUT_OF_RANGE
    }

    /// The namespace this queue serves.
    pub fn namespace(&self) -> u32 {
        self.nsid
    }

    /// The completion the last wait consumed. A completion with an error
    /// status is that entry, the slot behind the head, and it stays in the
    /// ring until the controller laps it, so it is read back from there.
    pub(super) fn last(&self) -> Completion {
        let entries = self.cursor.entries;
        let slot = (self.cursor.head + entries - 1) % entries;
        let at = self.cq.user_va() + slot as u64 * core::mem::size_of::<Completion>() as u64;
        // SAFETY: `slot` is below the ring's entries, which the completion
        // queue's DMA region holds (the assert in nvm::ring_wait).
        unsafe { read_volatile(at as *const Completion) }
    }
}

/// A command the controller never completed within its bound, said on the
/// console in plain words each time one is given up: each costs the whole
/// bound, so the lines come no faster than the commands do.
fn gave_up() -> i32 {
    let _ = nonos_libc::slice::bytes::debug_line(GAVE_UP);
    E_TIMEDOUT
}

/// Generic command status 0Bh, Invalid Namespace or Format (NVMe 2.0
/// 4.2.3.1, as recalled, unverified).
const INVALID_NAMESPACE: u8 = 0x0b;

/// Generic command status 80h, LBA Out of Range.
const LBA_OUT_OF_RANGE: u8 = 0x80;

const GAVE_UP: &[u8] = b"[NVME] the controller did not answer in time; the command was given up\n";

/// A disk gone from the bus, said once as its queue goes: every read and
/// write of its files is refused from then on (E_NODEV), none waited out.
fn gone() -> i32 {
    let _ = nonos_libc::slice::bytes::debug_line(GONE);
    E_NODEV
}

const GONE: &[u8] = b"[NVME] the disk is gone (pulled out or without power); reads and writes of its files now fail at once\n";
