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
//! The kernel quarter: a pod for each capsule the kernel runs, its roof
//! lit cyan and its light on the ground; an ember ruin for one it ended;
//! and the invisible wall round the quarter, seen only where a refused
//! call strikes it, as a spark and rings running out across the field.

use alloc::vec::Vec;

use super::boxes::block_box;
use super::frame::Frame;
use super::iso::Camera;
use super::palette::*;
use crate::world::layout::{block_origin, plot_wrapped, KERNEL_BLOCK, PLOTS};
use crate::world::{City, Spark};

/// How long a spark burns, and how long the ruin of an ended capsule stands.
pub const SPARK_MS: u64 = 2000;
pub const RUIN_MS: u64 = 5000;
const POD: u32 = 0xFF3A_4A5C;

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    for c in &city.capsules {
        let (body, light) = match c.exited_ms {
            None => (POD, KERNEL),
            Some(t) if c.killed && now.saturating_sub(t) < RUIN_MS => (0xFF3A_2A28, EMBER),
            Some(_) => continue,
        };
        let (bx, by) = block_origin(KERNEL_BLOCK);
        let (gx, gy) = cam.centre(bx + plot_wrapped(c.plot).0, by + plot_wrapped(c.plot).1);
        f.glow(gx, gy, hw, light, 70, 128);
        let p = block_box(f, cam, KERNEL_BLOCK, plot_wrapped(c.plot), hw / 2, hw / 2 + 2, body);
        f.glow(p.cx, p.cy - p.h, hw / 3 + 1, light, 220, 160);
    }
}

/// Where a spark strikes: on the wall beside the pod of its capsule, or, for a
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
    let live: Vec<&Spark> =
        city.sparks.iter().filter(|s| now >= s.t_ms && now - s.t_ms < SPARK_MS).collect();
    if live.is_empty() {
        return;
    }
    wall(f, cam, live.len() as u32);
    for s in live {
        let age = (now - s.t_ms) as i32;
        let left = (SPARK_MS as i32 - age) as u32 * 256 / SPARK_MS as u32;
        let (x, y) = strike(cam, city, s);
        let c = if s.killed { EMBER } else { SPARK };
        let ripple = 2 + age * cam.hw * 2 / SPARK_MS as i32;
        for k in 0..3 {
            let r = ripple - k * cam.hw / 2;
            if r > 1 {
                ellipse(f, x, y, r, c, left / (k as u32 + 2));
            }
        }
        let size = 2 + (32 - s.weight.leading_zeros()) as i32;
        f.glow(x, y, size * 2 + cam.hw / 2, c, left, 256);
        for d in 0..size * 2 {
            let fade = left * (size * 2 - d) as u32 / (size * 2) as u32;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                f.add_px(x + dx * d, y + dy * d, 0xFFFF_FFFF, fade);
            }
        }
    }
}

/// An upright ellipse outline, as a ring of the field seen edge-on.
fn ellipse(f: &mut Frame, cx: i32, cy: i32, r: i32, c: u32, alpha: u32) {
    let steps = r * 8;
    for i in 0..steps {
        let (s, co) = super::shapes::unit_circle(i, steps);
        f.add_px(cx + co * r / 1024, cy + s * r / 2048, c, alpha);
    }
}

/// The field round the quarter, faint, brighter for each spark burning.
fn wall(f: &mut Frame, cam: &Camera, burning: u32) {
    let (bx, by) = block_origin(KERNEL_BLOCK);
    let n = PLOTS;
    let corners = [
        cam.corner(bx, by),
        cam.corner(bx + n, by),
        cam.corner(bx + n, by + n),
        cam.corner(bx, by + n),
    ];
    let strength = (24 + burning * 8).min(80) as i32;
    for i in 0..4 {
        let ((x0, y0), (x1, y1)) = (corners[i], corners[(i + 1) % 4]);
        let steps = (x1 - x0).abs().max(1);
        for k in 0..=steps {
            let (x, y) = (x0 + (x1 - x0) * k / steps, y0 + (y1 - y0) * k / steps);
            for up in 0..cam.hw * 2 {
                f.add_px(x, y - up, KERNEL, (strength - up * strength / (cam.hw * 2)) as u32);
            }
        }
    }
}
