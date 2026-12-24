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

//! The ANS taken down (ans_start.rs), after a failure or when asked. The
//! controller goes off first (`apple_nvme_disable`), then RTKit is quiesced
//! and put to sleep (`apple_rtkit_shutdown`), then the coprocessor is halted
//! (AsahiLinux/linux at 8488d50bbc52, drivers/nvme/host/apple.c and
//! drivers/soc/apple/rtkit.c). Every wait is bounded and none can end the
//! undoing early. What could not be seen to stop keeps its memory: the rings
//! and the buffers of reads unless the controller was seen to go off and its
//! firmware said it sleeps, since a crashed one no longer answers for the
//! controller; the buffers of RTKit unless it said it sleeps. The SART is
//! cleared either way.
//!
//! Linux and m1n1 delete the I/O rings before they disable the controller.
//! This does not: clearing CC.EN deletes them (NVMe 2.0, 3.7.2).

use super::aic::Regs;
use super::ans_queue::{Stopped, RINGS_BYTES};
use super::ans_regs::*;
use super::ans_start::{Ans, Phase, Undo, Why};
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;
use super::rtkit::{ap_power, iop_power, power};

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    pub(super) fn fail(&mut self, why: Why, now: u64) {
        self.ended.why = why;
        let first = if self.enabled { Undo::Disable } else { Undo::Quiesce };
        if !self.enabled {
            self.stopped = Some(Stopped::seen());
        }
        self.enter(Phase::Undoing(first), now);
    }

    pub(super) fn undo(&mut self, step: Undo, now: u64) {
        if matches!(step, Undo::Shutdown | Undo::Disable) {
            // The firmware may wait for an answer; a broken one cannot sleep.
            let _ = self.serve_rtkit();
        }
        let done = match step {
            Undo::Shutdown => self.shut_down(),
            Undo::Disable => self.disable(),
            Undo::Quiesce | Undo::Sleep => self.ask_power(step),
            Undo::Release => return self.release(now),
        };
        if !done && !self.late(now) {
            return;
        }
        let next = match step {
            Undo::Shutdown => Undo::Disable,
            Undo::Disable => Undo::Quiesce,
            // Never asked to sleep unless it is quiet.
            Undo::Quiesce if done && self.session.is_some() => Undo::Sleep,
            Undo::Quiesce | Undo::Sleep | Undo::Release => Undo::Release,
        };
        self.asleep = step == Undo::Sleep && done && self.session.is_some();
        self.enter(Phase::Undoing(next), now);
    }

    fn shut_down(&mut self) -> bool {
        if !self.asked {
            self.port.write32(CC, CC_ENABLE | CC_SHN_NORMAL);
            self.asked = true;
        }
        self.port.read32(CSTS) & CSTS_SHST == CSTS_SHST_DONE
    }

    fn disable(&mut self) -> bool {
        if !self.asked {
            self.port.write32(CC, CC_ENABLE & !CC_EN);
            self.asked = true;
        }
        // Off is not ready and not failed, after having been ready: one still
        // on its way up reads not ready too. A dead window reads all ones.
        let csts = self.port.read32(CSTS);
        self.ready |= csts & (CSTS_RDY | CSTS_CFS) == CSTS_RDY;
        if self.ready && csts & (CSTS_RDY | CSTS_CFS) == 0 {
            self.stopped = Some(Stopped::seen());
        }
        self.stopped.is_some()
    }

    /// Ask RTKit for a power state and wait until it says it is in it. A
    /// session that broke is dropped: nothing more is said to it.
    fn ask_power(&mut self, step: Undo) -> bool {
        let quiesce = step == Undo::Quiesce;
        let Some(s) = self.session.as_mut() else { return true };
        if !self.asked {
            let m = match quiesce {
                true => ap_power(power::QUIESCED),
                false => iop_power(power::SLEEP),
            };
            if quiesce && !s.running() || s.send(m).is_err() {
                self.session = None;
                return true;
            }
            self.asked = true;
        }
        if s.poll(&mut self.memory).is_err() {
            self.session = None;
            return true;
        }
        match quiesce {
            true => s.boot.ap == power::QUIESCED,
            false => s.boot.iop == power::SLEEP,
        }
    }

    fn release(&mut self, now: u64) {
        if self.woken {
            self.port.set_cpu_control(0);
        }
        if self.enabled && !self.asleep {
            self.stopped = None;
        }
        self.session = None;
        self.ended.kept = self.memory.stop(self.asleep);
        if let Some(pa) = self.rings.take_if(|_| self.stopped.is_some()) {
            self.memory.frames.give_back(pa, RINGS_BYTES);
        }
        self.ended.rings_kept = self.rings.is_some();
        self.namespace = None;
        self.enter(Phase::Down, now);
    }
}
