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

//! The shutdown wipe's share of DMA: every frame a live grant still holds.
//!
//! Packet buffers carry the traffic this machine sent and received, a block
//! driver's staging buffers carry file contents, and the GPU's primary surface
//! is the last frame on screen. Those frames belong to no process VMA and to
//! no heap, so neither the process wipe nor the heap erase reaches them, and a
//! warm reset leaves DRAM rows intact. Runs after every device has stopped
//! mastering the bus (`claim::quiesce_all`), so nothing writes behind it.
//!
//! The other CPUs were stopped at an arbitrary instruction, and one of them may
//! hold a table's lock. Once all have halted it is taken from them; while one
//! may still run it is waited for a millisecond at most (`brief`), since
//! waiting without end would cost the shutdown.

use super::records::try_each;
use super::scrub::scrub;

/// Zero every frame a live grant holds, every run kept for a device's wipe,
/// and every run the allocator quarantines for a device. The grants stay
/// recorded; the machine is about to stop. The number of grants wiped, or
/// `None` if any of the three stayed held.
pub fn wipe_live_grants() -> Option<usize> {
    crate::smp::free_after_stop(&super::records::RECORDS);
    crate::smp::free_after_stop(&super::kept::KEPT);
    let (mut wiped, start) = (0usize, crate::time::now_ns());
    // A holder may be in a shootdown round waiting on this CPU.
    let again = || {
        crate::smp::serve_shootdowns();
        crate::hardware::broker::brief::within_a_millisecond(start)
    };
    let seen = try_each(
        |g| {
            scrub(g.physical_start, g.length);
            wiped += 1;
        },
        again,
    );
    // The runs kept for their devices' wipes hold the same traffic, and so do
    // the runs the allocator holds for a device.
    let kept = super::kept::scrub_all(again);
    let held = crate::memory::phys::quarantine::scrub_held(scrub, again);
    (seen && kept && held).then_some(wiped)
}
