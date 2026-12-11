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
//! Wet streets (art bible, section 3): the street mirrors the light of
//! what stands above it, darkened and broken by ripple. Down each column,
//! the street under a wall, past the pavement it stands on, mirrors that
//! wall about its foot, stretched and streaked as wet asphalt does.

use alloc::vec::Vec;
use nonos_city::render::building::scramble;

use super::gbuf::{kind, Gbuf};
use super::palette::*;

/// How much of the light the wet street gives back, of 256.
const GIVES: u32 = 150;
/// How far each light trails down its streak, in rows.
const STREAK: usize = 3;

/// The light each street pixel mirrors, a word a pixel.
pub fn reflect(g: &Gbuf) -> Vec<u32> {
    let mut out = alloc::vec![0u32; g.w * g.h];
    reflect_columns(g, &mut out, 0..g.w);
    out
}

/// The mirrored light of columns `cols` written again into `out`. A
/// column reads its own kinds and, for the ripple, the light of the column
/// either side: a column changed in `g` moves at most its neighbours.
pub fn reflect_columns(g: &Gbuf, out: &mut [u32], cols: impl Iterator<Item = usize>) {
    for x in cols {
        for y in 0..g.h {
            out[y * g.w + x] = 0;
        }
        let mut foot: Option<usize> = None;
        for y in 0..g.h {
            let i = y * g.w + x;
            match g.kind[i] {
                kind::LEFT | kind::RIGHT => foot = Some(y),
                kind::STREET => {
                    let Some(f) = foot else { continue };
                    // Twice as long as what it mirrors, and each light
                    // trailing down: the brightest of a few rows above.
                    let Some(src) = f.checked_sub((y - f) / 2) else { continue };
                    let ripple = (scramble(x as u32 / 2, y as u32, 3) % 3) as isize - 1;
                    let sx = (x as isize + ripple).clamp(0, g.w as isize - 1) as usize;
                    let mut best = 0u32;
                    for row in src.saturating_sub(STREAK)..=src {
                        let j = row * g.w + sx;
                        if matches!(g.kind[j], kind::LEFT | kind::RIGHT | kind::TOP)
                            && luma(g.emit[j]) > luma(best)
                        {
                            best = g.emit[j];
                        }
                    }
                    let fade = 256 - ((y - f) as u32 * 2).min(200);
                    out[i] = scale(best, GIVES * fade / 256);
                }
                _ => {}
            }
        }
    }
}
