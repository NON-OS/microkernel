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

//! A damage commit taken into the frame, pure, so the host proofs serve
//! commits exactly as the compositor does (server/handlers/damage_commit.rs
//! decodes and answers). Only where the sender's own layers are
//! (damage_bound.rs): damage past them is answered 0, not refused, since a
//! window that damages the place it just left was already repainted there
//! by its move. A part wholly under an opaque layer over it shows nothing
//! and is left (hidden.rs). A program past its frame's share is drawn whole
//! once and the rest of its commits that frame are not drawn (flood.rs).

use super::damage::{DamageAccumulator, Rect};
use super::flood::{Commit, Flood};
use super::hidden::shown_by_owner;
use super::scene::{Layer, SceneTable};
use super::scene_submit::rect_of;

/// What a commit touches.
pub struct Frame<'a> {
    pub scene: &'a mut SceneTable,
    pub damage: &'a mut DamageAccumulator,
    pub flood: &'a mut Flood,
    /// The canvas, width and height.
    pub canvas: (u32, u32),
}

/// `sender` drew `r` (cut to the canvas) at `now`.
pub fn commit(f: Frame<'_>, sender: u32, r: Rect, now: i64) -> Commit {
    let took = f.flood.commit(sender, now);
    let r = match took {
        Commit::Take => r,
        Commit::Whole => Rect { x: 0, y: 0, width: f.canvas.0, height: f.canvas.1 },
        Commit::Drop => return took,
    };
    for part in shown_by_owner(f.scene, r, sender) {
        f.damage.accumulate(part);
    }
    // What it drew there may let anything through: its layers there are
    // opaque again only when a present says so, or, drawn whole, when their
    // pixels are read (frame_pacer/compose.rs). A window drawn whole for a
    // flood is not read again: what it drew is not known.
    let whole = |l: &Layer| {
        let o = rect_of(l);
        took == Commit::Take
            && r.x <= o.x
            && r.y <= o.y
            && r.right() >= o.right()
            && r.bottom() >= o.bottom()
    };
    f.scene.drew(sender, |l| r.intersect(rect_of(l)).is_some(), whole);
    took
}
