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

//! The Ø over the board, filled by the share of the steps that are proven.
//! The shape is the picture of the mark every icon is cut from: only its
//! colours change.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::{roles, Opaque};

use super::ink;
use crate::about::data::proofs::judge::share::{Part, Share};
use crate::about::data::proofs::judge::state::State;

const MARK: &[u8] = include_bytes!("../../../../../assets/icons/nonos_logo.rgba");
const MARK_W: u32 = 512;
const MARK_H: u32 = 556;
/// Samples a side of one pixel takes, so the edges stay smooth.
const FINE: u32 = 4;

/// How wide the mark is at a height.
pub const fn width(h: u32) -> u32 {
    h * MARK_W / MARK_H
}

pub fn paint(fb: &mut PaintBuffer, (x, y): (u32, u32), h: u32, share: &Share) {
    let inks = [ink::of(State::Proven), ink::of(State::Failed), roles().border_strong];
    let w = width(h);
    for (py, px) in (0..h).flat_map(|py| (0..w).map(move |px| (py, px))) {
        if let Some(argb) = pixel((px, py), (w, h), share, &inks) {
            fb.blend_rect(x + px, y + py, 1, 1, argb);
        }
    }
}

/// One pixel of the mark: the inks of the parts its samples lie in, mixed by
/// how much of the mark each sample has.
fn pixel(at: (u32, u32), size: (u32, u32), share: &Share, inks: &[Opaque; 3]) -> Option<u32> {
    let mut parts = [0u32; 3];
    for (j, i) in (0..FINE).flat_map(|j| (0..FINE).map(move |i| (j, i))) {
        let mx = (at.0 * FINE + i) * MARK_W / (size.0 * FINE);
        let my = (at.1 * FINE + j) * MARK_H / (size.1 * FINE);
        let part = share.part(mx as i32 - MARK_W as i32 / 2, my as i32 - MARK_H as i32 / 2);
        let slot = match part {
            Part::Proven => 0,
            Part::Failed => 1,
            Part::Dark => 2,
        };
        parts[slot] += alpha(mx, my);
    }
    let all: u32 = parts.iter().sum();
    if all == 0 {
        return None;
    }
    let mixed = [16, 8, 0].iter().fold(0, |argb, &shift| {
        let of = |ink: &Opaque| (ink.argb() >> shift) & 0xFF;
        let sum: u32 = parts.iter().zip(inks).map(|(n, ink)| n * of(ink)).sum();
        argb | (sum / all) << shift
    });
    Some((all / (FINE * FINE)) << 24 | mixed)
}

fn alpha(x: u32, y: u32) -> u32 {
    MARK.get(((y * MARK_W + x) * 4 + 3) as usize).copied().map_or(0, u32::from)
}
