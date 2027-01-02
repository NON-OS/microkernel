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

//! The CPUs that have not answered the round in flight, by their marks.

use core::sync::atomic::Ordering;

use crate::sys::serial::Line;

/// Name them in `line`, or say there is none.
pub(super) fn say(line: &mut Line) {
    line.str(b" owing cpu=");
    let mut first = true;
    for cpu in owing() {
        if !first {
            line.str(b",");
        }
        first = false;
        line.dec(cpu as u64);
    }
    if first {
        line.str(b"none");
    }
}

/// The online CPUs whose mark says they owe the round in flight.
fn owing() -> impl Iterator<Item = usize> {
    (0..crate::smp::MAX_CPUS).filter(|&cpu| {
        crate::smp::cpu_is_online(cpu)
            && crate::smp::percpu::get(cpu)
                .is_some_and(|d| d.tlb_flush_pending.load(Ordering::Acquire) != 0)
    })
}
