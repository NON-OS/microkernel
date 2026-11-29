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

//! How busy the machine is: the scheduler ticks the capsules ran over the
//! ticks that passed, smoothed over two seconds so one busy moment does
//! not jolt what it drives. A capsule that exits takes its ticks with it;
//! a sum that falls is not a negative load, and leaves the level as it was.

use super::log2::{max, min};
use super::{Drive, Totals};

/// Seconds the load is averaged over.
const SMOOTH_S: f64 = 2.0;

impl Drive {
    pub(super) fn load(&mut self, now: &Totals, prev: &Totals, dt: f64) {
        let passed = now.ticks.saturating_sub(prev.ticks);
        if passed == 0 || now.busy < prev.busy {
            return;
        }
        let busy = min(max((now.busy - prev.busy) as f64 / passed as f64, 0.0), 1.0);
        self.cpu += (busy - self.cpu) * min(dt / SMOOTH_S, 1.0);
    }

    /// The smoothed load, 0.0 to 1.0.
    pub fn cpu(&self) -> f64 {
        self.cpu
    }
}
