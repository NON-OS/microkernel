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

//! A coprocessor brought up, or taken down whole (docs/apple/input-mtp.md): its
//! session woken, then stepped until it runs, with every buffer its RTKit asks
//! for given through `memory`, the IOMMU domain of the coprocessor. No step
//! waits: each takes at most MESSAGES_MAX messages and returns. The bring-up
//! is bounded twice, by BRING_UP_NS and by BRING_UP_MESSAGES. On a crash, a
//! refusal or a timeout, every run given is unmapped and then freed
//! (`Hold::release`) before the caller drops the domain, and how many
//! runs had to be kept, mapped, is said. Pure over the mailbox, the domain and
//! the frames.

use super::asc_mailbox::AscRegs;
use super::mtp_hold::Hold;
use super::rtkit_boot::Phase;
use super::rtkit_session::{Event, Session, SessionError};

/// From the start: past this a bring-up ends at the first step that hears
/// nothing. Linux gives the endpoints and each of the two power states a
/// second (drivers/soc/apple/rtkit.c, AsahiLinux/linux at 7ca6b7fb9274).
pub const BRING_UP_NS: u64 = 3_000_000_000;
/// Messages one step takes, so a coprocessor that never stops talking holds
/// nobody.
pub const MESSAGES_MAX: u32 = 16;
/// Messages a bring-up takes in all, for one that talks past its deadline.
pub const BRING_UP_MESSAGES: u32 = 1024;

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

/// A coprocessor woken and not yet running.
pub struct BringUp<R: AscRegs> {
    session: Session<R>,
    deadline: u64,
    taken: u32,
}

/// What a step came to.
pub enum Came<R: AscRegs> {
    Waking(BringUp<R>),
    Up(Session<R>),
}

impl<R: AscRegs> BringUp<R> {
    pub fn wake(regs: R, now: u64) -> Self {
        let deadline = now.saturating_add(BRING_UP_NS);
        BringUp { session: Session::wake(regs), deadline, taken: 0 }
    }

    /// As `wake`, for a coprocessor whose CPU was started just now: it says
    /// hello of itself, and nothing is sent before.
    pub fn listen(regs: R, now: u64) -> Self {
        let deadline = now.saturating_add(BRING_UP_NS);
        BringUp { session: Session::listen(regs), deadline, taken: 0 }
    }

    /// Where the handshake stands.
    pub fn phase(&self) -> Phase {
        self.session.boot.phase()
    }

    /// The power states last reported, that of the coprocessor and that it
    /// holds of this side, as they came; 0 where none did.
    pub fn power(&self) -> (u16, u16) {
        (self.session.boot.iop, self.session.boot.ap)
    }

    pub fn step<H: Hold>(mut self, memory: &mut H, now: u64) -> Result<Came<R>, Failed> {
        let mut heard = 0;
        while heard < MESSAGES_MAX && !self.session.running() {
            match self.session.poll(memory) {
                Ok(Event::Idle) => break,
                Ok(_) => heard += 1,
                Err(e) => return Err(failed(BringUpError::Session(e), memory)),
            }
        }
        if self.session.running() {
            return Ok(Came::Up(self.session));
        }
        self.taken = self.taken.saturating_add(heard);
        // Something heard is progress: a step that came late is not the
        // fault of the coprocessor.
        if now >= self.deadline && (heard == 0 || self.taken >= BRING_UP_MESSAGES) {
            return Err(failed(BringUpError::Timeout, memory));
        }
        Ok(Came::Waking(self))
    }
}

fn failed<H: Hold>(why: BringUpError, memory: &mut H) -> Failed {
    Failed { why, kept: memory.release() }
}
