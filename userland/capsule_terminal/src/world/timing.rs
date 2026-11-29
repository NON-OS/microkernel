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

//! What the world costs on this machine, measured where it runs: the time
//! to shade frames and to paint them, averaged and written to the debug log
//! once every five seconds in which frames were made, and never while the
//! world is still.

use alloc::format;

const EVERY_MS: i64 = 5_000;

#[derive(Default)]
pub struct Timing {
    shade_ms: i64,
    paint_ms: i64,
    frames: i64,
    since_ms: i64,
}

impl Timing {
    pub fn shaded(&mut self, ms: i64) {
        self.shade_ms += ms;
        self.frames += 1;
    }

    pub fn painted(&mut self, ms: i64) {
        self.paint_ms += ms;
    }

    /// Write the averages when five seconds of frames have gathered.
    pub fn report(&mut self, now_ms: i64, cols: usize, rows: usize) {
        if self.frames == 0 || now_ms - self.since_ms < EVERY_MS {
            return;
        }
        let (n, s, p) = (self.frames, self.shade_ms, self.paint_ms);
        let line = format!(
            "[WORLD] {cols}x{rows}: {n} frames in 5 s, shade {} ms, paint {} ms a frame\n",
            s / n,
            p / n
        );
        let _ = nonos_libc::mk_debug(line.as_ptr(), line.len());
        *self = Timing { since_ms: now_ms, ..Timing::default() };
    }
}

/// One line on the debug log when the number of lit windows changes, with
/// the rate that changed it: evidence the scene follows the kernel's own
/// counters, and quiet while nothing changes.
pub fn note(lit: usize, shown: &mut usize, rate: f64) {
    if lit == *shown {
        return;
    }
    *shown = lit;
    let line = format!("[WORLD] lit windows {lit}, context switches {} /s\n", rate as u64);
    let _ = nonos_libc::mk_debug(line.as_ptr(), line.len());
}
