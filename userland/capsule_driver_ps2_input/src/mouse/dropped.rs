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

//! Mouse events dropped on the way to the system, counted and said in plain
//! words by the rule of drop_run: those the kernel's input queue had no room
//! for, and those the driver's own queue of packets had no room for.

use nonos_libc::slice::debug_held::debug_line_if_held;

use super::drop_run::{DropRun, Say};

#[derive(Default)]
pub struct MouseDrops {
    run: DropRun,
    /// Every mouse event dropped since the driver started.
    pub total: u64,
    /// How many of the packet queue's drops are counted here.
    queue_seen: u64,
}

impl MouseDrops {
    pub const fn new() -> Self {
        Self { run: DropRun::new(), total: 0, queue_seen: 0 }
    }

    /// Count the packet queue's drops not counted yet: `dropped` is the
    /// queue's own count since the driver started.
    pub fn note_queue(&mut self, dropped: u64) {
        let lost = dropped.wrapping_sub(self.queue_seen);
        self.queue_seen = dropped;
        if lost > 0 {
            self.note(lost, false);
        }
    }

    /// Count `lost` more dropped events and then, when `through`, one that
    /// reached the system.
    pub fn note(&mut self, lost: u64, through: bool) {
        self.total = self.total.saturating_add(lost);
        let (run, say) = self.run.step(lost, through);
        self.run = run;
        let line = match say {
            Say::Nothing => return,
            Say::Began => alloc::string::String::from(
                "[driver_ps2] a queue on the way to the system is full; mouse input is being \
                 dropped\n",
            ),
            Say::Many(n) => {
                alloc::format!("[driver_ps2] {n} mouse events dropped so far; a queue is full\n")
            }
            Say::Ended(n) => alloc::format!(
                "[driver_ps2] mouse input gets through again; {n} events were dropped ({} since \
                 start): the pointer may have jumped or a click gone missing\n",
                self.total
            ),
        };
        let _ = debug_line_if_held(line.as_bytes());
    }
}
