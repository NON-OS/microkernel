// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The mark tile made on the host: the mark baked in a square frame large
//! enough that the tile holds it with its glow, every field quantised to a
//! byte, then deflated with its header. The loader only decodes.

use alloc::vec::Vec;

use crate::bake::bake;
use crate::tile::{oct, Tile, ACROSS, AO, COVER, FRES, GLOW, HALO, INLAY, KEY, PLANES, RX, RY};

pub use crate::pack_span::SPAN;

/// The tile `size` square, baked in a frame `size / SPAN` square.
pub fn make(size: u32) -> Tile {
    let frame = (size as f32 / SPAN) as u32;
    let b = bake(frame, frame);
    let off = (frame - size) / 2;
    let mut t = Tile::new(size);
    let n = (size * size) as usize;
    let q = |v: f32| (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    for y in 0..size {
        for x in 0..size {
            let i = ((y + off) * frame + x + off) as usize;
            let o = (y * size + x) as usize;
            let g = b.glow[i];
            t.planes[GLOW * n + o] = q(g / (1.0 + g));
            t.planes[COVER * n + o] = q(b.cover[i]);
            if let Some(s) = b.surf[i] {
                let (rx, ry) = oct(s.r);
                t.planes[RX * n + o] = rx;
                t.planes[RY * n + o] = ry;
                t.planes[FRES * n + o] = q(s.fres);
                t.planes[AO * n + o] = q(s.ao);
                t.planes[KEY * n + o] = q(s.key);
                t.planes[INLAY * n + o] = q(s.inlay);
                t.planes[ACROSS * n + o] = q((s.across + 2.0) / 4.0);
            }
        }
    }
    debug_assert_eq!(t.planes.len(), PLANES * n);
    halo(&mut t);
    t
}

/// The bloom of the inlay: the inlay plane blurred wide, a box three times
/// over each way, normalised so its peak fills the byte.
fn halo(t: &mut Tile) {
    let (s, n) = (t.size as usize, (t.size * t.size) as usize);
    let mut b: alloc::vec::Vec<f32> = t.planes[INLAY * n..(INLAY + 1) * n]
        .iter()
        .zip(&t.planes[COVER * n..(COVER + 1) * n])
        .map(|(&i, &c)| i as f32 * c as f32 / 255.0)
        .collect();
    let r = s / 40;
    for _ in 0..3 {
        for along_x in [true, false] {
            let mut out = alloc::vec![0.0f32; n];
            for line in 0..s {
                let at = |i: usize| if along_x { line * s + i } else { i * s + line };
                for i in 0..s {
                    let (lo, hi) = (i.saturating_sub(r), (i + r).min(s - 1));
                    let sum: f32 = (lo..=hi).map(|k| b[at(k)]).sum();
                    out[at(i)] = sum / (2 * r + 1) as f32;
                }
            }
            b = out;
        }
    }
    let peak = b.iter().cloned().fold(1e-6f32, f32::max);
    for (o, v) in t.planes[HALO * n..(HALO + 1) * n].iter_mut().zip(&b) {
        *o = (v / peak * 255.0) as u8;
    }
}

/// The tile as the loader stores it: header, then zlib of the filtered
/// planes.
pub fn pack(t: &Tile) -> Vec<u8> {
    let raw = t.filtered();
    let mut out = Tile::header(t.size).to_vec();
    out.extend_from_slice(&[0x78, 0x01]);
    out.extend(crate::deflate::deflate(&raw));
    let (mut a, mut s) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65_521;
        s = (s + a) % 65_521;
    }
    out.extend_from_slice(&((s << 16) | a).to_be_bytes());
    out
}
