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
//! the flicker tick moves of tower (each tower keeps its own) only that tower
//! flickering pixels change, where it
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
    /// The flicker tick of each tower, modulo 7, as the scene shows it.
    ticks: Vec<u8>,
    /// The sea under the sky, kept for the view (sea.rs).
    pub sea: super::sea::Sea,
}

/// The finished towers of `placed`, which the still scene keeps, and the
/// rising ones, drawn over it each frame; each in `placed` order.
pub fn finished(
    placed: &[super::tower::Placed],
) -> (Vec<super::tower::Placed>, Vec<super::tower::Placed>) {
    placed.iter().partition(|(s, _)| super::tower_kept::keeps(s))
}

/// The pixel of `g` a sprite box pixel `at` lands on, its foot at `foot`.
fn spot(s: &Sprite, g: &Gbuf, foot: (i64, i64), at: (i64, i64)) -> Option<usize> {
    let (x, y) = (foot.0 + s.d.0 + at.0, foot.1 + s.d.1 + at.1);
    (x >= 0 && y >= 0 && (x as usize) < g.w && (y as usize) < g.h)
        .then(|| y as usize * g.w + x as usize)
}

/// The frame pixels sprite `s` covers, its foot at `foot`.
fn area(s: &Sprite, foot: (i64, i64)) -> Area {
    let (x, y) = (foot.0 + s.d.0, foot.1 + s.d.1);
    [x, y, x + s.w as i64, y + s.h as i64]
}

/// Lay `s` at tick `t` into `g` as Gbuf::put would, marking what it wins.
fn lay_owned(s: &Sprite, g: &mut Gbuf, owner: &mut [u32], mark: u32, foot: (i64, i64), t: u8) {
    s.each(t, |p| {
        let Some(j) = spot(s, g, foot, p.at) else { return };
        if p.depth >= g.depth[j] {
            (g.depth[j], g.kind[j], g.lift[j]) = (p.depth, p.kind, p.lift);
            (g.albedo[j], g.emit[j]) = (p.texel.albedo, p.texel.emit);
            owner[j] = mark;
        }
    });
}

/// Move `s` flicker from tick `from` to tick `to` where it holds `g`:
/// first every pixel `from` changed back to the base, then `to` laid on.
fn repatch(
    s: &Sprite,
    g: &mut Gbuf,
    owner: &[u32],
    mark: u32,
    foot: (i64, i64),
    (from, to): (u8, u8),
) {
    for pass in [from, to] {
        for f in s.flicker.iter().filter(|f| f.tick == pass) {
            let at = (f.at.0 as i64, f.at.1 as i64);
            let Some(j) = spot(s, g, foot, at).filter(|&j| owner[j] == mark) else { continue };
            let tx = if pass == to { f.texel } else { f.base };
            (g.albedo[j], g.emit[j]) = (tx.albedo, tx.emit);
        }
    }
}

#[path = "still_lay.rs"]
mod still_lay;
#[path = "still_part.rs"]
mod still_part;
