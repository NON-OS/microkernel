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

//! What an I/O wait does between rounds of polling its completion ring. It
//! used to spin a core for the whole latency of a command, up to the 30 s a
//! stalled DRAM-less drive may take. Now each round of polls (the shared
//! the DEADLINE_CHECK_SPINS of the loop) ends in a park on the controller MSI-X
//! interrupt, as the waits of the xHCI driver do, or, with no vector bound, a
//! sleep of IDLE_MS. A command that completes within the round never parks.
//! The sleep was a yield, which hands the processor only to a process of
//! higher rank: on one CPU a slow disk held it for a command's whole
//! latency, and a process of lower rank, the desktop and its input among
//! them, waited that long. The AHCI driver sleeps the same between looks.

use nonos_libc::{mk_idle_ms, slice::into::irq_wait_into};

use crate::clock::{self, Budget};

/// Ceiling on one park. The interrupt wakes the wait as the completion
/// lands, so this bounds only the path where none comes: a command that
/// never completes costs a wakeup every 2 ms, not a core.
const PARK_MS: u64 = 2;
/// One sleep between rounds with no vector bound.
const IDLE_MS: u64 = 1;

#[derive(Clone, Copy)]
pub(crate) struct Park {
    /// The MSI-X grant the I/O completion queue signals; 0 for none.
    grant: u64,
    /// The delivery count last seen on it.
    seq: u64,
}

impl Park {
    pub(crate) const fn on(grant: u64) -> Self {
        Self { grant, seq: 0 }
    }

    /// Park until the interrupt or PARK_MS, whichever is first; spurious
    /// wakes only end the park early. A grant the kernel refuses is dropped,
    /// and the queue sleeps IDLE_MS a round from then on.
    fn step(&mut self) {
        if self.grant != 0 && irq_wait_into(self.grant, self.seq, PARK_MS, &mut self.seq) >= 0 {
            return;
        }
        self.grant = 0;
        let _ = mk_idle_ms(IDLE_MS);
    }
}

/// The deadline of a wait on `budget`, parking before each check of the
/// clock. A clock that cannot be read spends the budget at once.
pub(super) fn parked(budget: Budget, park: &mut Park) -> impl FnMut() -> bool + '_ {
    move || {
        park.step();
        budget.spent(clock::uptime_ms())
    }
}
