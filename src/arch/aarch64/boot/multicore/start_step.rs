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

//! The steps of the start of a secondary, in order. Pure, so the proofs hold
//! the numbers to those of `asm/start_step.h`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Step {
    /// Its first instructions in the kernel ran, MMU off.
    Entered = 1,
    Stacked,
    /// It runs at EL1.
    Dropped,
    MmuOn,
    /// Its first store to the stack went well and Rust runs on it.
    Rust,
    /// Its share of the interrupt controller and its timer are up.
    Interrupts,
}

impl Step {
    pub const ALL: [Self; 6] =
        [Self::Entered, Self::Stacked, Self::Dropped, Self::MmuOn, Self::Rust, Self::Interrupts];

    /// None for a CPU that said nothing, and for a word no CPU writes.
    pub fn of(word: u64) -> Option<Self> {
        Self::ALL.into_iter().find(|&step| step as u64 == word)
    }

    pub const fn text(self) -> &'static [u8] {
        match self {
            Self::Entered => b"kernel entry",
            Self::Stacked => b"stack found",
            Self::Dropped => b"EL1",
            Self::MmuOn => b"MMU on",
            Self::Rust => b"Rust on its stack",
            Self::Interrupts => b"interrupts set up",
        }
    }
}

/// An exception before the CPU had the vectors of the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    pub level: u64,
    pub esr: u64,
    pub elr: u64,
    pub far: u64,
}
