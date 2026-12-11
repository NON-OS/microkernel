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

//! A coprocessor brought up, or taken down whole (docs/apple/input.md): its
//! session woken and polled until it runs, with every buffer its RTKit asks
//! for given through `memory`, the IOMMU domain of the coprocessor. The wait is
//! bounded twice: by the deadline of the caller and by POLLS_MAX polls, so it
//! never spins without end. On a crash, a refusal or a timeout, every run
//! given is unmapped and then freed (`CoprocMemory::stop`) before the
//! caller drops the domain, and how many runs had to be kept, mapped, is
//! said. Pure over the mailbox, the domain and the frames.

use super::asc_mailbox::AscRegs;
use super::coproc_memory::{CoprocMemory, DmaFrames, DmaSpace};
use super::rtkit_session::{Session, SessionError};

/// Polls a bring-up may take, whatever the deadline says.
pub const POLLS_MAX: u32 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BringUpError {
    Session(SessionError),
    Timeout,
}

/// Why bring-up failed, and the runs whose unmap failed: those stay
/// mapped and their memory is never freed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed {
    pub why: BringUpError,
    pub kept: usize,
}

pub fn bring_up<R: AscRegs, S: DmaSpace, F: DmaFrames>(
    regs: R,
    memory: &mut CoprocMemory<S, F>,
    expired: impl Fn() -> bool,
) -> Result<Session<R>, Failed> {
    let mut session = Session::wake(regs);
    let mut why = BringUpError::Timeout;
    for _ in 0..POLLS_MAX {
        if session.running() {
            return Ok(session);
        }
        if expired() {
            break;
        }
        if let Err(e) = session.poll(memory) {
            why = BringUpError::Session(e);
            break;
        }
    }
    if why == BringUpError::Timeout && session.running() {
        return Ok(session);
    }
    Err(Failed { why, kept: memory.stop() })
}
