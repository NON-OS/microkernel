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

//! The world lines on the debug log: evidence of what it follows and
//! what the player did, quiet while nothing changes.

use alloc::format;
use core::sync::atomic::{AtomicU8, Ordering};

/// One line when the number of lit windows changes, with the rate that
/// changed it: evidence the scene follows the counters of the kernel.
pub fn note(lit: usize, shown: &mut usize, rate: f64) {
    if lit == *shown {
        return;
    }
    *shown = lit;
    let line = format!("[WORLD] lit windows {lit}, context switches {} /s\n", rate as u64);
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// A line naming any art that did not decode and is not drawn.
pub fn broken(names: &[&str]) {
    if !names.is_empty() {
        let line = format!("[WORLD] art not drawn, did not decode: {names:?}\n");
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
}

/// One line on the debug log for each E, naming the place it was pressed
/// at, so a recorded session shows what the player did.
pub fn pressed(spot: Option<nonos_scene::Spot>) {
    let line = format!("[WORLD] E at {spot:?}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}

/// The place the figure last stood at, as `near` logged it: 0 none, else
/// one more than the index of the place.
static NEAR: AtomicU8 = AtomicU8::new(0);

/// One line on the debug log each time the figure arrives at a different
/// place, or leaves them all: how a recorded walk is known to have arrived.
pub fn near(spot: Option<nonos_scene::Spot>, (x, z): (f32, f32)) {
    let at = spot.map_or(0, |s| s as u8 + 1);
    if NEAR.swap(at, Ordering::Relaxed) != at {
        let line = format!("[WORLD] near {spot:?} at x {x:.1}, z {z:.1}\n");
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
}

/// The walking keys last logged as held, as `held` saw them.
static HELD: AtomicU8 = AtomicU8::new(0);

/// One line each time the set of walking keys held down changes, with
/// where the figure stands, so a recorded walk shows what the window was
/// told and where each press left the figure.
pub fn held(bits: u8, at: Option<(f32, f32)>) {
    if HELD.swap(bits, Ordering::Relaxed) != bits {
        let (x, z) = at.unwrap_or((0.0, 0.0));
        let line = format!("[WORLD] keys held {bits:04b} at x {x:.1}, z {z:.1}\n");
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
}
