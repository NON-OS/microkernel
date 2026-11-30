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

//! host-side harness map them the same way.
//!
//! The caller samples monotonically increasing totals: context switches,
//! IPC messages, and the bytes (or messages) its network side moved in and
//! out, each with the uptime they were read at. On NONOS those are
//! `MkProcStat`'s `context_switches` and `ipc_messages`, and the summed
//! `ipc_rx` / `ipc_tx` of the `net.*` capsules.

mod log2;
mod sample;

pub use log2::log2;

mod cpu;
mod totals;

pub use totals::Totals;

use crate::Inputs;
use crate::LAMPS;

#[derive(Default)]
pub struct Drive {
    pub(super) last: Option<Totals>,
    pub(super) switch_avg: f64,
    pub(super) ipc_avg: f64,
    pub(super) lit: usize,
    pub(super) lamp_hold: [f64; LAMPS],
    pub(super) carry: f64,
    pub(super) cpu: f64,
    /// The last rates, for a status line.
    pub switch_rate: f64,
    pub ipc_rate: f64,
}

impl Drive {
    pub fn new() -> Drive {
        Drive::default()
    }

    pub(super) fn fill(&self, inp: &mut Inputs) {
        for (i, w) in inp.windows.iter_mut().enumerate() {
            *w = if i < self.lit { 1.0 } else { 0.0 };
        }
        inp.cpu = self.cpu as f32;
        for (k, l) in inp.lamps.iter_mut().enumerate() {
            *l = if self.lamp_hold[k] > 0.0 { 1.0 } else { 0.0 };
        }
    }

    pub fn lit(&self) -> usize {
        self.lit
    }
}
