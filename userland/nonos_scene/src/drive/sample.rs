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

//! The mapping's rules, each chosen so the scene comes to rest when the
//! machine is at its usual pace:
//! - Lit windows step with a 4 s moving average of the context-switch
//!   rate on a log scale, moving only once the average is three quarters
//!   of a step from the count shown.
//! - Particles mark a surge of IPC: one per doubling of the rate over its
//!   own 10 s average, per second.
//! - A lamp comes on with network traffic in its direction and holds for
//!   10 s after the last of it.

use super::log2::{log2, max, min};
use super::{Drive, Totals};
use crate::Inputs;
use crate::WINDOWS;

/// Steps on the log scale: 100 switches a second lights the first window.
const WINDOW_BASE: f64 = 100.0;
const LAMP_HOLD_S: f64 = 10.0;

impl Drive {
    /// Fold in a sample and say what the scene shows. The first sample, and
    /// one whose clock or totals went backwards (a reset), is a baseline.
    pub fn sample(&mut self, now: Totals) -> Inputs {
        let mut inp = Inputs::default();
        let prev = match self.last.replace(now) {
            Some(p) if now.at_ms > p.at_ms && now.switches >= p.switches && now.ipc >= p.ipc => p,
            _ => {
                self.fill(&mut inp);
                return inp;
            }
        };
        let dt = (now.at_ms - prev.at_ms) as f64 / 1000.0;
        self.switch_rate = (now.switches - prev.switches) as f64 / dt;
        self.ipc_rate = (now.ipc - prev.ipc) as f64 / dt;

        self.switch_avg += (self.switch_rate - self.switch_avg) * min(dt / 4.0, 1.0);
        let level = min(max(log2(self.switch_avg / WINDOW_BASE), 0.0), WINDOWS as f64);
        // The count follows the level rounded, and moves only once the
        // level is three quarters of a step away from it.
        if level >= self.lit as f64 + 0.75 || level < self.lit as f64 - 0.75 {
            self.lit = (level + 0.25) as usize;
        }

        let surge = log2(self.ipc_rate / (2.0 * max(self.ipc_avg, 50.0)));
        self.ipc_avg += (self.ipc_rate - self.ipc_avg) * min(dt / 10.0, 1.0);
        self.carry += max(surge, 0.0) * dt * 1.5;
        let n = self.carry as u32;
        self.carry -= n as f64;
        inp.release = n.min(8);

        self.load(&now, &prev, dt);
        let moved = [now.net_in > prev.net_in, now.net_out > prev.net_out];
        for (k, m) in moved.into_iter().enumerate() {
            self.lamp_hold[k] = if m { LAMP_HOLD_S } else { max(self.lamp_hold[k] - dt, 0.0) };
        }
        self.fill(&mut inp);
        inp
    }
}
