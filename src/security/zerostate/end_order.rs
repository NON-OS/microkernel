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

//! The order of an ordinary power-off or restart, from the disks' flush to
//! the hand-off. Pure, so kernel_proofs runs it with a machine whose parts
//! fail, and nothing a part answers can keep the machine on or up.

/// What the order drives; `terminate` is the kernel's.
pub(crate) trait Machine {
    type Way;
    type Wiped;
    /// Never made: the hand-off does not come back.
    type Gone;

    fn leave(&mut self);
    fn read_way(&mut self) -> Self::Way;
    fn mask_interrupts(&mut self);
    fn stop_begins(&mut self);
    fn stop_others(&mut self);
    fn others_halted(&mut self) -> bool;
    fn halt_by_nmi(&mut self);
    fn all_halted(&mut self);
    fn wipe(&mut self, halted: bool) -> Self::Wiped;
    fn enter(&mut self, way: Self::Way, wiped: Self::Wiped) -> Self::Gone;
    fn say(&mut self, line: &'static [u8]);
}

/// After the stop: which CPUs run, so a machine silent past it is wiping.
pub(crate) const HALTED: &[u8] = b"[ZS] every other cpu has halted: wiping memory";
pub(crate) const NOT_HALTED: &[u8] = b"[ZS] a cpu did not halt: wiping what this one can";
/// After the wipe.
pub(crate) const WIPED: &[u8] = b"[ZS] the wipe has finished";
/// Before the firmware is asked, so a machine silent past it waits on that.
pub(crate) const HANDING_OVER: &[u8] = b"[ZS] handing the machine to the firmware";

pub(crate) fn end<M: Machine>(m: &mut M) -> M::Gone {
    m.leave();
    // The way off is read now, as the other CPUs still run, so nothing past
    // the stop takes the ACPI tables' lock (arch::power::prepared).
    let way = m.read_way();
    // A tick or a device interrupt in the wipe would take locks and touch
    // memory the wipe has gone past, or switch to another process for good.
    m.mask_interrupts();
    m.stop_begins();
    m.stop_others();
    // The stop is taken only where interrupts are let in; a CPU masked in a
    // long walk never took it and went on behind the wipe. So the wipe waits,
    // bounded, for every CPU to say it halted, and halts by NMI any that has
    // not (NKA-2026-077).
    let mut halted = m.others_halted();
    if !halted {
        m.halt_by_nmi();
        halted = m.others_halted();
    }
    if halted {
        m.all_halted();
    }
    m.say(if halted { HALTED } else { NOT_HALTED });
    let wiped = m.wipe(halted);
    m.say(WIPED);
    m.say(HANDING_OVER);
    m.enter(way, wiped)
}
