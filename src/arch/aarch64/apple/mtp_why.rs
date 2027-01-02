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

//! Closer to why MTP stands still than its step alone: what its CPU and the
//! power states said when a start ran out of time. Pure.

use super::asc_cpu::{Words, CPU_RUN};
use super::mtp_state::Off;
use super::rtkit_boot::Phase;

/// Either bit of the status word set reads as an idle CPU (macOS 26.7.3,
/// 25G342).
const CPU_IDLE: u32 = 0b11;

/// How a start stood when it was given up.
#[derive(Clone, Copy, Debug)]
pub struct Stood {
    pub phase: Phase,
    /// The power states reported last, 0 where none was.
    pub iop: u16,
    pub ap: u16,
    pub found: Words,
    /// Read before the CPU was halted.
    pub left: Words,
}

impl Stood {
    /// `off`, or what it waited for where that is only that time ran out.
    pub fn why(&self, off: Off) -> Off {
        if off != Off::Timeout {
            return off;
        }
        match self.phase {
            _ if self.left.control == u32::MAX => Off::NothingThere,
            Phase::Hello if self.found.control & CPU_RUN != 0 => Off::Asleep,
            Phase::Hello if self.left.control & CPU_RUN == 0 => Off::NotRun,
            Phase::Hello if self.left.status & CPU_IDLE != 0 => Off::Idle,
            Phase::Power if self.iop != 0 => Off::IopPower,
            Phase::ApPower if self.ap == 0 => Off::ApSilent,
            Phase::ApPower => Off::ApPower,
            // Both were on once, and the coprocessor left that state.
            Phase::Running => Off::IopPower,
            _ => off,
        }
    }
}
