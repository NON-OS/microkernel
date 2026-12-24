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

//! When the kernel's input queue has no room, an event the driver posts is
//! dropped. A drop is never left unsaid: the first drop of a run is said, a
//! long run is said again every SAY_EVERY drops, and once SETTLE events in a
//! row have got through the run is over and how many were lost is said. A
//! queue that is full now and then makes one run, not a line per event.

/// How many drops in one run go by between two lines about it.
pub const SAY_EVERY: u64 = 1024;
/// How many events in a row have to get through to end a run.
pub const SETTLE: u64 = 32;

/// The run the driver keeps: drops since the run began, and events that got
/// through since the last drop.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct DropRun {
    pub lost: u64,
    pub through: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Say {
    Nothing,
    /// The first drop after events got through.
    Began,
    /// The run has reached this many drops.
    Many(u64),
    /// Events get through again; this many were dropped in the run.
    Ended(u64),
}

impl DropRun {
    pub const fn new() -> Self {
        Self { lost: 0, through: 0 }
    }

    /// The run after `lost` more drops and then, when `through`, an event
    /// that went through.
    pub const fn step(self, lost: u64, through: bool) -> (Self, Say) {
        let was = self.lost;
        let mut run = self;
        if lost > 0 {
            run.lost = was.saturating_add(lost);
            run.through = 0;
        }
        let said = if lost > 0 && was == 0 {
            Say::Began
        } else if run.lost / SAY_EVERY > was / SAY_EVERY {
            Say::Many(run.lost)
        } else {
            Say::Nothing
        };
        if through && run.lost > 0 {
            run.through += 1;
            if run.through >= SETTLE {
                return (Self::new(), Say::Ended(run.lost));
            }
        }
        (run, said)
    }
}
