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
//! The Agora, the way to other people: a stall for each peer met over Nym,
//! visitors walking the plaza, and a beacon while a message is fresh.

use super::figure::figure;
use super::frame::Frame;
use super::hall::block_box;
use super::iso::Camera;
use super::palette::*;
use crate::world::layout::{block_origin, AGORA_BLOCK};
use crate::world::City;

pub const STALLS: usize = 8;
/// The stalls stand along the two far edges of the plaza.
const STALL_PLOTS: [(i32, i32); STALLS] =
    [(0, 0), (2, 0), (4, 0), (6, 0), (0, 2), (0, 4), (0, 6), (6, 6)];
/// The loop visitors walk, round the middle of the plaza.
const LOOP: (i32, i32, i32, i32) = (1, 2, 5, 5);

/// The plot `step` steps along the loop.
fn walk(step: u32) -> (i32, i32) {
    let (x0, y0, x1, y1) = LOOP;
    let (w, h) = (x1 - x0, y1 - y0);
    let s = (step % (2 * (w + h)) as u32) as i32;
    match s {
        s if s < w => (x0 + s, y0),
        s if s < w + h => (x1, y0 + s - w),
        s if s < 2 * w + h => (x1 - (s - w - h), y1),
        s => (x0, y1 - (s - 2 * w - h)),
    }
}
pub const BEACON_MS: u64 = 1500;

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let a = &city.agora;
    let shown = a.peers.len().min(STALLS);
    for (i, at) in STALL_PLOTS.iter().take(shown).enumerate() {
        block_box(f, cam, AGORA_BLOCK, *at, hw / 2, hw / 2, AGENTS[i % AGENTS.len()]);
    }
    let (bx, by) = block_origin(AGORA_BLOCK);
    for i in 0..shown {
        let (tx, ty) = walk((now / 500) as u32 + i as u32 * 5);
        let (x, y) = cam.centre(bx + tx, by + ty);
        figure(f, x, y, hw, AGENTS[i % AGENTS.len()]);
    }
    let fresh = a.messages_in + a.messages_out > 0 && now.saturating_sub(a.last_ms) < BEACON_MS;
    if fresh {
        let (x, y) = cam.centre(bx + 3, by + 3);
        let alpha = (256 - now.saturating_sub(a.last_ms) * 256 / BEACON_MS) as u32;
        for up in 0..hw * 4 {
            f.blend(x, y - up, SEALED, alpha);
            f.blend(x + 1, y - up, SEALED, alpha / 2);
        }
    }
}
