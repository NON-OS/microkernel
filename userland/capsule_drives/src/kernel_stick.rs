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

//! The stick as this kernel serves it to the service: not at all. The
//! kernel grants no process a right to a plugged-in stick, and a capsule
//! that makes a call its manifest does not allow is ended, not refused
//! (src/syscall/contract/deny/verdict.rs), so the service makes no stick
//! call. Every one answers that it has no right, and Files says USB drives
//! cannot be opened. The kernel grant for a stick brings the calls.

use nonos_drives::{Stat, Stick, StickError};

pub struct KernelStick;

/// Whether the kernel grants this service writes to a stick: it does not.
pub const fn writes_granted() -> bool {
    false
}

impl Stick for KernelStick {
    fn stat(&mut self) -> Result<Option<Stat>, StickError> {
        Err(StickError::NoRight)
    }

    fn read(&mut self, _lba: u64, _out: &mut [u8]) -> Result<(), StickError> {
        Err(StickError::NoRight)
    }

    fn write(&mut self, _generation: u32, _lba: u64, _data: &[u8]) -> Result<(), StickError> {
        Err(StickError::NoRight)
    }

    fn flush(&mut self) -> Result<(), StickError> {
        Err(StickError::NoRight)
    }
}
