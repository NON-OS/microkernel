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

//! The order of the power-off wipe, and what is said for each part it could
//! not reach. Pure, so kernel_proofs runs it with a machine whose parts fail.

/// The parts of the machine a secret may be left in. Each wipes its part and
/// says whether it could; none waits for a lock without end.
pub(crate) trait Parts {
    /// Every claimed device stopped from mastering the bus.
    fn devices(&mut self) -> bool;
    fn volume_key(&mut self) -> bool;
    fn key_vault(&mut self) -> bool;
    fn dma_frames(&mut self) -> bool;
    fn boot_frame(&mut self) -> bool;
    /// Every user frame, by the page tables of each live address space.
    fn user_spaces(&mut self, halted: bool) -> bool;
    fn process_ranges(&mut self) -> bool;
    fn kernel_stacks(&mut self) -> bool;
    fn names(&mut self) -> bool;
    fn log(&mut self) -> bool;
    fn serial_tail(&mut self) -> bool;
    fn heap(&mut self) -> bool;
    fn say(&mut self, line: &'static [u8]);
}

pub(crate) const PARTS: usize = 13;

/// Every part in turn, `halted` when every other CPU has halted; true when
/// none was skipped. A part skipped is said, always.
///
/// Devices first: one still mastering the bus would write its buffers back
/// behind the wipe. Then the keys, which open what stays on the disks, so
/// they are gone if anything later faults. Then what no heap erase reaches.
/// The log goes after every part that may write to it, and the heap last,
/// since the walks above read it.
pub(crate) fn wipe<P: Parts>(p: &mut P, halted: bool) -> bool {
    type Part<P> = (fn(&mut P, bool) -> bool, &'static [u8]);
    let parts: [Part<P>; PARTS] = [
        (|p, _| p.devices(), b"[ZS] devices not all stopped: a table's lock was held"),
        (|p, _| p.volume_key(), b"[ZS] volume key not wiped: its lock was held"),
        (|p, _| p.key_vault(), b"[ZS] key vault held: its keys go with the heap, not before"),
        (|p, _| p.dma_frames(), b"[ZS] DMA frames not all wiped: a table's lock was held"),
        (|p, _| p.boot_frame(), b"[ZS] boot framebuffer not wiped: its driver holds it"),
        // A CPU still running may draw the desktop again.
        (|_, halted| halted, b"[ZS] boot framebuffer may be drawn again: a cpu did not halt"),
        (|p, h| p.user_spaces(h), b"[ZS] user frames not scrubbed: the paging lock is held"),
        // These walk locks and stacks a CPU still running may be on.
        (|p, h| h && p.process_ranges(), b"[ZS] process ranges not wiped: held, or a cpu runs"),
        (|p, h| h && p.kernel_stacks(), b"[ZS] kernel stacks not wiped: held, or a cpu runs"),
        (|p, _| p.names(), b"[ZS] host name not wiped: its lock was held"),
        (|p, _| p.log(), b"[ZS] kernel log not wiped: its lock was held"),
        (|p, _| p.serial_tail(), b"[ZS] serial tail not wiped: its lock was held"),
        (|p, _| p.heap(), b"[ZS] heap not wiped whole: a byte read back set"),
    ];
    let mut whole = true;
    for (part, skipped) in parts {
        if !part(p, halted) {
            p.say(skipped);
            whole = false;
        }
    }
    whole
}
