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

//! The splash's emblem two ways, for the tests: as the splash draws it, its
//! covers counted a row at a time, and each pixel shaded from the shape on
//! its own.

use alloc::vec::Vec;

use crate::command::builtin::neofetch::emblem_light::shade_at;
use crate::command::builtin::neofetch::emblem_shape::{EMBLEM_H, EMBLEM_W};
use crate::paint::fetch::fetch_emblem::{render, width_for};

/// The emblem `h` high over `bg` as the splash draws it, ARGB, 0 clear.
pub fn drawn(h: u32, bg: u32) -> Vec<u32> {
    render(h, bg)
}

/// The same, each pixel shaded from the shape itself.
pub fn shaded(h: u32, bg: u32) -> Vec<u32> {
    let w = width_for(h);
    let size = (EMBLEM_W as f32 / w as f32, EMBLEM_H as f32 / h as f32);
    let rgb = [bg >> 16 & 0xFF, bg >> 8 & 0xFF, bg & 0xFF];
    (0..h * w)
        .map(|i| {
            let (u, v) = ((i % w) as f32, (i / w) as f32);
            let at = shade_at(u * size.0, v * size.1, size, rgb);
            at.map_or(0, |c| 0xFF00_0000 | c[0] << 16 | c[1] << 8 | c[2])
        })
        .collect()
}
