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
//! The kernel quarter: a house for each capsule the kernel runs, ember for
//! one it ended, and the invisible wall around the quarter that a refused
//! call strikes with a spark.

use super::frame::Frame;
use super::hall::block_box;
use super::iso::Camera;
use super::palette::*;
use crate::world::layout::{block_origin, plot_wrapped, KERNEL_BLOCK, PLOTS};
use crate::world::{City, Spark};

/// How long a spark burns, and how long the house of an ended capsule stands.
pub const SPARK_MS: u64 = 2000;
pub const RUIN_MS: u64 = 5000;

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    for c in &city.capsules {
        let colour = match c.exited_ms {
            None => KERNEL,
            Some(t) if c.killed && now.saturating_sub(t) < RUIN_MS => EMBER,
            Some(_) => continue,
        };
        block_box(f, cam, KERNEL_BLOCK, plot_wrapped(c.plot), hw / 2, hw / 2, colour);
    }
}

/// Where a spark strikes: on the wall beside the house of its capsule, or for a
/// box refusals, at the near corner of the quarter.
fn strike(cam: &Camera, city: &City, s: &Spark) -> (i32, i32) {
    let (bx, by) = block_origin(KERNEL_BLOCK);
    let (tx, ty) = match s.capsule {
        Some(i) => plot_wrapped(city.capsules[i].plot),
        None => (PLOTS, PLOTS),
    };
    let (x, y) = cam.centre(bx + tx, by + ty);
    (x, y - cam.hw / 2)
}

/// The sparks still burning and, while any burns, the wall they show.
pub fn sparks(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let live: alloc::vec::Vec<&Spark> =
        city.sparks.iter().filter(|s| now >= s.t_ms && now - s.t_ms < SPARK_MS).collect();
    if live.is_empty() {
        return;
    }
    wall(f, cam);
    for s in live {
        let age = (now - s.t_ms) as i32;
        let alpha = (256 - age * 256 / SPARK_MS as i32) as u32;
        let (x, y) = strike(cam, city, s);
        let c = if s.killed { EMBER } else { SPARK };
        let reach = 2 + (32 - s.weight.leading_zeros()) as i32 + age * cam.hw / SPARK_MS as i32;
        for d in 0..reach {
            let fade = alpha * (reach - d) as u32 / reach as u32;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                f.blend(x + dx * d, y + dy * d / 2, c, fade);
            }
        }
    }
}

/// The boundary of the quarter as a faint shimmer, shown only when struck.
fn wall(f: &mut Frame, cam: &Camera) {
    let (bx, by) = block_origin(KERNEL_BLOCK);
    let n = PLOTS;
    let corners = [
        cam.corner(bx, by),
        cam.corner(bx + n, by),
        cam.corner(bx + n, by + n),
        cam.corner(bx, by + n),
    ];
    for i in 0..4 {
        let (x0, y0) = corners[i];
        let (x1, y1) = corners[(i + 1) % 4];
        let steps = (x1 - x0).abs().max(1);
        for k in 0..=steps {
            let x = x0 + (x1 - x0) * k / steps;
            let y = y0 + (y1 - y0) * k / steps;
            for up in 0..cam.hw {
                f.blend(x, y - up, KERNEL, (40 - up * 40 / cam.hw) as u32);
            }
        }
    }
}
