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
//! The Agora, the way to other people: a fountain at the heart of the plaza, a
//! market stall under a striped awning for each peer met over Nym, those
//! peers walking the plaza, and a column of light while a message is fresh.

use super::boxes::block_box;
use super::figure::figure;
use super::frame::{mix, Frame};
use super::iso::Camera;
use super::light::{face, LEFT};
use super::palette::*;
use super::shapes::{drum, ring};
use crate::world::layout::{block_origin, AGORA_BLOCK};
use crate::world::City;

pub const STALLS: usize = 8;
pub const BEACON_MS: u64 = 1500;
/// The stalls stand along the two far edges of the plaza.
const STALL_PLOTS: [(i32, i32); STALLS] =
    [(0, 0), (2, 0), (4, 0), (6, 0), (0, 2), (0, 4), (0, 6), (6, 6)];
/// The loop round the fountain where visitors stand, spaced along it.
const LOOP: (i32, i32, i32, i32) = (1, 1, 5, 5);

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

fn fountain(f: &mut Frame, cam: &Camera) {
    let hw = cam.hw;
    let (bx, by) = block_origin(AGORA_BLOCK);
    let (x, y) = cam.centre(bx + 3, by + 3);
    ring(f, x, y, hw * 3 / 2, (hw / 4).max(1), face(0xFFB8_B0A4, LEFT));
    ring(f, x, y, hw * 5 / 4, hw * 5 / 4, WATER);
    f.glow(x, y, hw, WATER_GLINT, 50, 128);
    drum(f, x, y, hw / 4 + 1, hw / 2, face(0xFFB8_B0A4, LEFT), 0xFFD0_C8BC);
}

fn stall(f: &mut Frame, cam: &Camera, at: (i32, i32), c: u32) {
    let hw = cam.hw;
    let p = block_box(f, cam, AGORA_BLOCK, at, hw / 2, hw / 3, 0xFF5A_4A3C);
    let roof = p.cy - p.h;
    let a = hw * 3 / 5;
    for dx in -a..a {
        let stripe = if (dx + a) / (hw / 5).max(1) % 2 == 0 { c } else { 0xFFF0_ECE4 };
        let half = dx.abs() / 2;
        f.vspan(
            p.cx + dx,
            roof - a / 2 + half - 2,
            roof + a / 2 - half,
            mix(stripe, 0xFF00_0000, (dx > 0) as u32 * 70),
        );
    }
}

pub fn draw(f: &mut Frame, cam: &Camera, city: &City, now: u64) {
    let hw = cam.hw;
    let a = &city.agora;
    let shown = a.peers.len().min(STALLS);
    for (i, at) in STALL_PLOTS.iter().take(shown).enumerate() {
        stall(f, cam, *at, AGENTS[i % AGENTS.len()]);
    }
    fountain(f, cam);
    let (bx, by) = block_origin(AGORA_BLOCK);
    for i in 0..shown {
        let (tx, ty) = walk(i as u32 * 5);
        let (x, y) = cam.centre(bx + tx, by + ty);
        figure(f, x, y, hw, AGENTS[i % AGENTS.len()]);
    }
    let since = now.saturating_sub(a.last_ms);
    if a.messages_in + a.messages_out > 0 && since < BEACON_MS {
        let (x, y) = cam.centre(bx + 3, by + 3);
        let alpha = (256 - since * 256 / BEACON_MS) as u32;
        for up in 0..hw * 6 {
            let fade = alpha * (hw * 6 - up) as u32 / (hw * 6) as u32;
            for dx in -1..=1 {
                f.add_px(x + dx, y - up, SEALED, fade / (1 + dx.unsigned_abs()));
            }
        }
        f.glow(x, y, hw * 2, SEALED, alpha / 2, 128);
    }
}
