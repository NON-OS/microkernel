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
//! The still scene kept: the ground and every finished tower in view, laid
//! into a G-buffer of its own and copied into each frame, the moving city
//! drawn over the copy. Each pixel remembers which tower won it, so when the
//! flicker tick moves the flickering pixels of only that tower change, where it
//! still holds them: a flicker changes the light of a pixel, never what stands
//! there. When the look of a tower (tower_kept.rs) changes, only the box it
//! covered and now covers is laid again: the ground and every tower over
//! that box, in order, drawn into a buffer of the box alone through the
//! view moved to it, then copied in. Drawing that cannot leave the box can
//! only give the box the pixels of the frame. A new view, size or set of
//! towers lays the whole frame; a tower rising or a sprite waiting sets the
//! kept scene aside, and the frame is drawn as before.

use alloc::vec::Vec;

use super::building::Spec;
use super::gbuf::Gbuf;
use super::iso::View;
use super::tower_sprite::Sprite;

/// A box of frame pixels: left, top, right, bottom, the last two exclusive.
pub type Area = [i64; 4];

#[derive(Default)]
pub struct Still {
    view: Option<(View, usize, usize)>,
    towers: Vec<(Spec, (i64, i64), Area)>,
    g: Option<Gbuf>,
    /// Which tower holds each pixel: its place in `towers`, from 1; 0 none.
    owner: Vec<u32>,
    tick: u8,
}

/// The pixel sprite pixel `i` lands on in `g`, its foot at `foot`.
fn spot(s: &Sprite, g: &Gbuf, foot: (i64, i64), i: usize) -> Option<usize> {
    let (x, y) = (foot.0 + s.d.0 + (i % s.g.w) as i64, foot.1 + s.d.1 + (i / s.g.w) as i64);
    (x >= 0 && y >= 0 && (x as usize) < g.w && (y as usize) < g.h).then(|| y as usize * g.w + x as usize)
}

/// The frame pixels sprite `s` covers, its foot at `foot`.
fn area(s: &Sprite, foot: (i64, i64)) -> Area {
    let (x, y) = (foot.0 + s.d.0, foot.1 + s.d.1);
    [x, y, x + s.g.w as i64, y + s.g.h as i64]
}

/// Lay `s` at tick `t` into `g` as Gbuf::put would, marking what it wins.
fn lay_owned(s: &Sprite, g: &mut Gbuf, owner: &mut [u32], mark: u32, foot: (i64, i64), t: u8) {
    let mut patch = s.flicker.iter().filter(|f| f.1 == t).peekable();
    for i in 0..s.g.albedo.len() {
        let depth = s.g.depth[i];
        let (mut albedo, mut emit) = (s.g.albedo[i], s.g.emit[i]);
        if patch.peek().is_some_and(|f| f.0 == i as u32) {
            if let Some(f) = patch.next() {
                (albedo, emit) = (f.2.albedo, f.2.emit);
            }
        }
        let Some(j) = spot(s, g, foot, i).filter(|_| depth != i32::MIN) else { continue };
        if depth >= g.depth[j] {
            (g.depth[j], g.kind[j], g.lift[j], g.albedo[j], g.emit[j]) = (depth, s.g.kind[i], s.g.lift[i], albedo, emit);
            owner[j] = mark;
        }
    }
}

/// Move `s` flicker from tick `from` to tick `to` where it holds `g`:
/// first every pixel `from` changed back to the base, then `to` laid on.
fn repatch(s: &Sprite, g: &mut Gbuf, owner: &[u32], mark: u32, foot: (i64, i64), (from, to): (u8, u8)) {
    for pass in [from, to] {
        for &(i, _, tx) in s.flicker.iter().filter(|f| f.1 == pass) {
            let Some(j) = spot(s, g, foot, i as usize).filter(|&j| owner[j] == mark) else { continue };
            let i = i as usize;
            (g.albedo[j], g.emit[j]) = if pass == to { (tx.albedo, tx.emit) } else { (s.g.albedo[i], s.g.emit[i]) };
        }
    }
}

#[path = "still_lay.rs"]
mod still_lay;
