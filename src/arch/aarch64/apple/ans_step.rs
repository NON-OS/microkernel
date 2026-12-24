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

//! Which step of the start of the ANS follows which (ans_start.rs), and how
//! long each step, up or down, may take.

use super::aic::Regs;
use super::ans_regs::{AnsPort, CAP};
use super::ans_start::Ans;
use super::ans_start_types::*;
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;

impl Step {
    pub(super) fn next(self) -> Phase {
        Phase::Up(match self {
            Step::Cpu => Step::Rtkit,
            Step::Rtkit => Step::BootStatus,
            Step::BootStatus => Step::Enable,
            Step::Enable => Step::Ready,
            Step::Ready => Step::Identify,
            Step::Identify => Step::CreateIoCq,
            Step::CreateIoCq => Step::CreateIoSq,
            Step::CreateIoSq => return Phase::Live,
        })
    }
}

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    pub(super) fn bound(&self, phase: Phase) -> u64 {
        match phase {
            Phase::Up(Step::Rtkit) => RTKIT_MS,
            Phase::Up(Step::BootStatus) => BOOT_STATUS_MS,
            Phase::Up(Step::Ready) | Phase::Undoing(Undo::Disable) => {
                (self.port.read64(CAP) >> 24 & 0xff).max(1) * READY_UNIT_MS
            }
            Phase::Undoing(Undo::Shutdown) => SHUTDOWN_MS,
            Phase::Up(Step::Cpu | Step::Enable) | Phase::Undoing(_) => POWER_MS,
            // The commands have ADMIN_MS each; the step a little more.
            Phase::Up(_) => ADMIN_MS + POWER_MS,
            Phase::Live | Phase::Down => 0,
        }
    }
}
