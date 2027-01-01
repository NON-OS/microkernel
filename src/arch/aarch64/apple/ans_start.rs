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

//! The Apple ANS NVMe controller from its reset to its I/O ring, as steps
//! (ans_start_types.rs) in the order of AsahiLinux/linux at 8488d50bbc52,
//! drivers/nvme/host/apple.c (`apple_nvme_reset_work`), and back down. Each
//! call of `advance` does a bounded piece of one step; a step ends within its
//! time, or after TURNS_MAX calls under a clock that stands still. Any
//! failure undoes what was done, in reverse: the controller off, the
//! coprocessor asleep and halted, every range out of the SART, and memory
//! given back only if nothing can reach it. It needs a SART of a known
//! layout and an `AnsModel`; the M5 has neither, so nothing starts there.
//!
//! Linux asks for one I/O queue with Set Features once the rings exist; m1n1
//! asks for none (src/nvme.c at 1c6e5d8914), and neither does this.

use super::aic::Regs;
use super::ans_namespace::Namespace;
use super::ans_queue::{Queues, Rings, Stopped, RINGS_BYTES};
use super::ans_regs::{AnsModel, AnsPort};
pub use super::ans_start_types::*;
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::{DmaFrames, RUN};
use super::rtkit_session::Session;
use super::sart_memory::SartMemory;

pub struct Ans<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> {
    pub(super) port: P,
    pub(super) memory: SartMemory<S, F>,
    pub(super) mailbox: M,
    pub(super) model: AnsModel,
    pub(super) phase: Phase,
    pub(super) due: u64,
    /// Calls since the clock last moved, and what it said then.
    pub(super) turns: u32,
    pub(super) clock: u64,
    /// The command or the message of this step went out.
    pub(super) asked: bool,
    /// The coprocessor was started, or found running, and spoken to.
    pub(super) woken: bool,
    pub(super) session: Option<Session<M>>,
    pub(super) asleep: bool,
    pub(super) rings: Option<u64>,
    /// CC.EN was set over the rings, and CSTS.RDY was seen since. Before
    /// that no register of the controller is touched on the way down.
    pub(super) enabled: bool,
    pub(super) ready: bool,
    pub(super) queues: Queues,
    pub(super) namespace: Option<Namespace>,
    /// Dropped again if the firmware does not go to sleep after it.
    pub(super) stopped: Option<Stopped>,
    pub(super) ended: Ended,
}

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    /// The memory of the rings taken and nothing touched, or None when there
    /// is none, or not aligned.
    pub fn new(
        port: P,
        mailbox: M,
        model: AnsModel,
        mut memory: SartMemory<S, F>,
        now: u64,
    ) -> Option<Self> {
        let pa = Self::take_rings(&mut memory.frames)?;
        Some(Ans {
            port,
            memory,
            mailbox,
            model,
            phase: Phase::Up(Step::Cpu),
            due: now.saturating_add(POWER_MS),
            turns: 0,
            clock: now,
            asked: false,
            woken: false,
            session: None,
            asleep: false,
            rings: Some(pa),
            enabled: false,
            ready: false,
            queues: Queues::new(Rings::at(pa)),
            namespace: None,
            stopped: None,
            ended: Ended { why: Why::Asked, kept: 0, rings_kept: false },
        })
    }

    /// Memory for the rings, aligned as they need.
    pub(super) fn take_rings(frames: &mut F) -> Option<u64> {
        let pa = frames.take(RINGS_BYTES)?;
        if pa == 0 || !pa.is_multiple_of(RUN) || pa.checked_add(RINGS_BYTES).is_none() {
            frames.give_back(pa, RINGS_BYTES);
            return None;
        }
        Some(pa)
    }

    /// One bounded piece of a start or of a stop. When live or down, nothing.
    pub fn advance(&mut self, now: u64) -> Phase {
        self.turns = if now > self.clock { 0 } else { self.turns.saturating_add(1) };
        self.clock = self.clock.max(now);
        match self.phase {
            Phase::Up(step) => match self.up(step, now) {
                Ok(true) => self.enter(step.next(), now),
                Err(why) => self.fail(why, now),
                Ok(false) if self.late(now) => self.fail(Why::Timeout(step), now),
                Ok(false) => {}
            },
            Phase::Undoing(step) => self.undo(step, now),
            Phase::Live | Phase::Down => {}
        }
        self.phase
    }

    pub(super) fn late(&self, now: u64) -> bool {
        now >= self.due || self.turns >= TURNS_MAX
    }

    pub(super) fn enter(&mut self, phase: Phase, now: u64) {
        self.phase = phase;
        self.turns = 0;
        self.asked = false;
        self.due = now.saturating_add(self.bound(phase));
    }
}
