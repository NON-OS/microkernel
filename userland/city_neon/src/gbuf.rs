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
//! What a frame is drawn into before it is lit: for every pixel what the
//! surface is (albedo), the light it gives off (emissive), how near it is,
//! what kind of surface it is, and how high above the street it stands.
//! The light pass reads all of them.

use alloc::vec::Vec;

/// The kinds of surface, which light and weather treat differently.
pub mod kind {
    pub const SKY: u8 = 0;
    /// The street, always wet: it mirrors the light above it.
    pub const STREET: u8 = 1;
    pub const WALK: u8 = 2;
    pub const TOP: u8 = 3;
    pub const LEFT: u8 = 4;
    pub const RIGHT: u8 = 5;
}

pub struct Gbuf {
    pub w: usize,
    pub h: usize,
    pub albedo: Vec<u32>,
    pub emit: Vec<u32>,
    /// Larger is nearer the eye.
    pub depth: Vec<i32>,
    pub kind: Vec<u8>,
    /// Pixels above the street.
    pub lift: Vec<i16>,
}

/// One surface pixel, as the shader of a face gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Texel {
    pub albedo: u32,
    pub emit: u32,
}

impl Gbuf {
    pub fn new(w: usize, h: usize) -> Gbuf {
        let n = w * h;
        Gbuf {
            w,
            h,
            albedo: alloc::vec![0; n],
            emit: alloc::vec![0; n],
            depth: alloc::vec![i32::MIN; n],
            kind: alloc::vec![kind::SKY; n],
            lift: alloc::vec![0; n],
        }
    }

    /// Clears every buffer to open sky.
    pub fn clear(&mut self) {
        self.albedo.fill(0);
        self.emit.fill(0);
        self.depth.fill(i32::MIN);
        self.kind.fill(kind::SKY);
        self.lift.fill(0);
    }

    /// Writes `t` at (x, y) if it is on the frame and at least as near as
    /// what is there.
    pub fn put(&mut self, (x, y): (i64, i64), depth: i32, k: u8, lift: i16, t: Texel) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        if depth < self.depth[i] {
            return;
        }
        self.depth[i] = depth;
        self.kind[i] = k;
        self.lift[i] = lift;
        self.albedo[i] = t.albedo;
        self.emit[i] = t.emit;
    }

    /// Writes `t` at (x, y) as `put` does; where something nearer stands,
    /// adds `ghost` to its light instead, so a figure behind a wall shows
    /// through it as a silhouette.
    pub fn put_or_ghost(
        &mut self,
        at: (i64, i64),
        depth: i32,
        k: u8,
        lift: i16,
        t: Texel,
        ghost: u32,
    ) {
        let (x, y) = at;
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        if depth < self.depth[y as usize * self.w + x as usize] {
            self.shine(at, ghost);
        } else {
            self.put(at, depth, k, lift, t);
        }
    }

    /// Adds light at (x, y) without changing what is there: a sign halo
    /// or the pool of a lamp.
    pub fn shine(&mut self, (x, y): (i64, i64), c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let i = y as usize * self.w + x as usize;
            self.emit[i] = crate::palette::add(self.emit[i], c);
        }
    }
}
