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

//! The running kernel as `end_order` ends it: each step of the order, one
//! call into the part of the kernel that does it.

use core::convert::Infallible;

use super::end_order::Machine;
use crate::arch::interrupt_controller::{broadcast_ipi, Ipi};
use crate::arch::power::{enter, prepare_waiting, PowerOff, Prepared, Wiped};
use crate::security::hardening::zerostate_shutdown_wipe;

/// The machine `end_order` ends.
pub(super) struct Running {
    pub(super) off: PowerOff,
    pub(super) leave_ms: u64,
}

impl Machine for Running {
    type Way = Prepared;
    type Wiped = Wiped;
    type Gone = Infallible;

    fn leave(&mut self) {
        super::leave::run(self.off, self.leave_ms);
    }

    fn read_way(&mut self) -> Prepared {
        prepare_waiting()
    }

    fn mask_interrupts(&mut self) {
        crate::arch::cpu::disable_interrupts();
    }

    fn stop_begins(&mut self) {
        crate::smp::stop_begins();
    }

    fn stop_others(&mut self) {
        let _ = broadcast_ipi(Ipi::Stop);
    }

    fn others_halted(&mut self) -> bool {
        crate::smp::others_halted()
    }

    fn halt_by_nmi(&mut self) {
        crate::smp::send_panic_ipi();
    }

    fn all_halted(&mut self) {
        // SAFETY: called by the order only once every other CPU has said it
        // halted, and with interrupts masked here, where nothing unmasks them
        // again; no lock is held across the leave phase.
        unsafe { crate::smp::stop_done() };
    }

    fn wipe(&mut self, halted: bool) -> Wiped {
        zerostate_shutdown_wipe(halted)
    }

    fn enter(&mut self, way: Prepared, wiped: Wiped) -> Infallible {
        enter(self.off, way, wiped)
    }

    fn say(&mut self, line: &'static [u8]) {
        crate::sys::serial::println(line);
    }
}
