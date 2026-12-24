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

//! What the rings of the ANS (ans_queue.rs) are given, give back and refuse.

use super::ans_command::Buffer;
use super::ans_entry::TCB_BYTES;
use super::ans_read::Beyond;
use super::ans_tags::Ring;
use super::coproc_memory_types::RUN;

/// The memory of one ring, by physical address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RingAt {
    pub commands: u64,
    pub completions: u64,
    pub tcbs: u64,
}

impl RingAt {
    /// Where the TCB of a tag is.
    pub(super) fn tcb(&self, tag: u8) -> u64 {
        self.tcbs + u64::from(tag) * TCB_BYTES as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rings {
    pub admin: RingAt,
    pub io: RingAt,
    /// The page Identify is answered in.
    pub identify: u64,
}

/// Six rings and tables and the Identify page, each in a run of its own.
pub const RINGS_BYTES: u64 = 7 * RUN;

impl Rings {
    /// The rings in the RINGS_BYTES of memory at `pa`.
    pub fn at(pa: u64) -> Self {
        let run = |n: u64| pa + n * RUN;
        Rings {
            admin: RingAt { commands: run(0), completions: run(1), tcbs: run(2) },
            io: RingAt { commands: run(3), completions: run(4), tcbs: run(5) },
            identify: run(6),
        }
    }
}

/// Why the rings stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A completion for a tag the controller does not have.
    TagRange(u16),
    /// A completion for a tag that is not out on that ring, or not any more.
    NotOut(u8),
    /// The NVMMU did not drop the TCB of the tag.
    Invalidate(u8),
    Timeout(u8),
    /// The controller was turned off.
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendError {
    Refused(Beyond),
    /// Every tag of the ring is out.
    Busy,
    Fault(Fault),
    /// The controller has not started, or no longer runs.
    NotLive,
}

/// A command the controller finished. Status 0 is success; under any other
/// the buffer holds nothing that was asked for.
#[derive(Debug, PartialEq, Eq)]
pub struct Done {
    pub ring: Ring,
    pub tag: u8,
    pub status: u16,
    pub result: u32,
    pub buffer: Option<Buffer>,
}

/// The controller was seen to be off: it reaches no command memory.
#[derive(Debug)]
pub struct Stopped(());

impl Stopped {
    /// Only for ans_undo.rs, of a controller never enabled, or one whose
    /// CSTS read not ready and not failed after it had been ready.
    pub(super) fn seen() -> Self {
        Stopped(())
    }
}
