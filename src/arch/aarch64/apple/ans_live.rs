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

//! The ANS once it is live (ans_start.rs): commands sent and completed, and
//! the controller stopped. Any fault of the rings or of RTKit takes it down
//! whole; there is no abort. The buffer of a read that never completed comes
//! back from `take_back` once it is down, and only if the controller was seen
//! to be off with its firmware sound.

use super::aic::Regs;
use super::ans_command::{Buffer, Read};
use super::ans_namespace::Namespace;
use super::ans_queue::{Done, SendError};
use super::ans_regs::AnsPort;
use super::ans_start::{Ans, Ended, Phase, Undo, Why};
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;
use super::sart_memory::SartMemory;

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// How it ended, once it is down.
    pub fn ended(&self) -> Option<Ended> {
        (self.phase == Phase::Down).then_some(self.ended)
    }

    /// What the coprocessor was given, and what the SART holds for it.
    pub fn memory(&self) -> &SartMemory<S, F> {
        &self.memory
    }

    /// What may be read. None when it is not live.
    pub fn namespace(&self) -> Option<&Namespace> {
        self.namespace.as_ref().filter(|_| self.phase == Phase::Live)
    }

    /// Send a read, to complete before `due`; it comes back when not sent.
    pub fn submit(&mut self, c: Read, due: u64) -> Result<u8, (SendError, Read)> {
        match &self.namespace {
            Some(n) if self.phase == Phase::Live => self.queues.submit(&self.port, n, c, due),
            _ => Err((SendError::NotLive, c)),
        }
    }

    /// The next completion, or none yet. An error says why it is not live,
    /// `Asked` before it ever was; after one it is going down, so `advance`
    /// until it is.
    pub fn poll(&mut self, now: u64) -> Result<Option<Done>, Why> {
        if self.phase != Phase::Live {
            return Err(self.ended.why);
        }
        let r = self.serve_rtkit();
        let r = r.and_then(|()| self.queues.poll(&self.port, now).map_err(Why::Queue));
        if let Err(why) = r {
            self.fail(why, now);
        }
        r
    }

    /// Stop it, in order. Reads still out are given up.
    pub fn stop(&mut self, now: u64) {
        match self.phase {
            Phase::Live => {
                self.ended.why = Why::Asked;
                self.enter(Phase::Undoing(Undo::Shutdown), now);
            }
            Phase::Up(_) => self.fail(Why::Asked, now),
            Phase::Undoing(_) | Phase::Down => {}
        }
    }

    /// A buffer of a read that never completed, once it is down.
    pub fn take_back(&mut self) -> Option<Buffer> {
        self.queues.take_back(self.stopped.as_ref().filter(|_| self.phase == Phase::Down)?)
    }
}
