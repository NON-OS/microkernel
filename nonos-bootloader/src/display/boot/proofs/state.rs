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

//! The state word each line of the proofs carries.

use crate::kernel_verify::KernelProof;

/// VERIFIED and FAILED are verdicts this loader reached itself. PRESENT is an
/// item it carries without checking, for the kernel to check. NOT CHECKED is a
/// check this loader left out. ON and OFF are
/// the platform's switches.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Verified,
    Failed,
    Absent,
    Present,
    NotChecked,
    NotMeasured,
    On,
    Off,
}

impl State {
    /// For the proof of a kernel that carries one.
    pub const fn of(proof: KernelProof) -> Self {
        match proof {
            KernelProof::Refused => State::Failed,
            KernelProof::PathOnly => State::NotChecked,
            KernelProof::Stark => State::Verified,
        }
    }

    pub const fn word(self) -> &'static [u8] {
        match self {
            State::Verified => b"VERIFIED",
            State::Failed => b"FAILED",
            State::Absent => b"ABSENT",
            State::Present => b"PRESENT",
            State::NotChecked => b"NOT CHECKED",
            State::NotMeasured => b"NOT MEASURED",
            State::On => b"ON",
            State::Off => b"OFF",
        }
    }
}
