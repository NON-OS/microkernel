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

//! The mark tile: the baked surface of the mark at one canonical size, as
//! the loader carries it. Ten planes of a byte a pixel (the reflected
//! direction in two, fresnel, coverage, occlusion, key light, inlay, place
//! across the face, glow, the bloom of the inlay), each row stored as differences from its left
//! neighbour and the whole deflated. Decoding needs only inflate.

use alloc::vec;
use alloc::vec::Vec;

use crate::math::{sqrt, v3, V3};

pub const PLANES: usize = 10;
pub const RX: usize = 0;
pub const RY: usize = 1;
pub const FRES: usize = 2;
pub const COVER: usize = 3;
pub const AO: usize = 4;
pub const KEY: usize = 5;
pub const INLAY: usize = 6;
pub const ACROSS: usize = 7;
pub const GLOW: usize = 8;
/// The inlay blurred wide: the bloom its light throws, before the beat
/// sets how bright.
pub const HALO: usize = 9;

const MAGIC: &[u8; 4] = b"NXMT";

/// A tile `size` square, plane by plane.
pub struct Tile {
    pub size: u32,
    pub planes: Vec<u8>,
}

impl Tile {
    pub fn new(size: u32) -> Tile {
        Tile { size, planes: vec![0; PLANES * (size * size) as usize] }
    }

    pub fn plane(&self, p: usize) -> &[u8] {
        let n = (self.size * self.size) as usize;
        &self.planes[p * n..(p + 1) * n]
    }

    /// The planes, each row as differences from the left: what is deflated.
    pub fn filtered(&self) -> Vec<u8> {
        let s = self.size as usize;
        let mut out = self.planes.clone();
        for row in out.chunks_mut(s) {
            for x in (1..s).rev() {
                row[x] = row[x].wrapping_sub(row[x - 1]);
            }
        }
        out
    }

    /// A tile from its stored bytes: magic, size, then the zlib stream.
    pub fn decode(bytes: &[u8]) -> Option<Tile> {
        if bytes.len() < 8 || &bytes[..4] != MAGIC {
            return None;
        }
        let size = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
        let n = PLANES * (size * size) as usize;
        let mut planes = nonos_inflate::zlib_within(&bytes[8..], n)?;
        if planes.len() != n {
            return None;
        }
        for row in planes.chunks_mut(size as usize) {
            for x in 1..row.len() {
                row[x] = row[x].wrapping_add(row[x - 1]);
            }
        }
        Some(Tile { size, planes })
    }

    /// The header the stored bytes begin with.
    pub fn header(size: u32) -> [u8; 8] {
        let s = size.to_le_bytes();
        [MAGIC[0], MAGIC[1], MAGIC[2], MAGIC[3], s[0], s[1], s[2], s[3]]
    }
}

/// A unit direction to two bytes, on the octahedron unfolded to a square.
pub fn oct(d: V3) -> (u8, u8) {
    let s = d.x.abs() + d.y.abs() + d.z.abs();
    let (mut x, mut y) = (d.x / s, d.y / s);
    if d.z < 0.0 {
        let (ox, oy) = (x, y);
        x = (1.0 - oy.abs()) * if ox >= 0.0 { 1.0 } else { -1.0 };
        y = (1.0 - ox.abs()) * if oy >= 0.0 { 1.0 } else { -1.0 };
    }
    let q = |v: f32| ((v * 0.5 + 0.5) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    (q(x), q(y))
}

/// Two bytes back to a unit direction.
pub fn unoct(a: u8, b: u8) -> V3 {
    let (x, y) = (a as f32 / 255.0 * 2.0 - 1.0, b as f32 / 255.0 * 2.0 - 1.0);
    let z = 1.0 - x.abs() - y.abs();
    let (mut x, mut y) = (x, y);
    if z < 0.0 {
        let (ox, oy) = (x, y);
        x = (1.0 - oy.abs()) * if ox >= 0.0 { 1.0 } else { -1.0 };
        y = (1.0 - ox.abs()) * if oy >= 0.0 { 1.0 } else { -1.0 };
    }
    let l = sqrt(x * x + y * y + z * z).max(1e-6);
    v3(x / l, y / l, z / l)
}
