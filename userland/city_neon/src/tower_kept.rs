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
//! Finished towers kept drawn. The pixels of a finished tower follow from what
//! of its spec they read (`look`) and the distance of the view; the view place
//! only moves them. So each is drawn once into a sprite of its own, all
//! seven ways it flickers (tower_sprite.rs), and laid into the frame after
//! until its look changes. `put` keeps the nearest write and the later of
//! equals, so laying the pixels of a sprite with `put` gives the frame the tower
//! drawn straight in would. A rising tower, whose builders shine light onto
//! what is under them, is drawn straight in, and so is one waiting for its
//! sprite: a frame draws at most BUDGET of them, and the sprites hold at
//! most CAP bytes, and none is drawn with under a MiB of the room of the caller.

use alloc::collections::BTreeMap;

use super::{building::Spec, gbuf::Gbuf, iso::View, tower_sprite::Sprite};

/// Sprites drawn a frame at most; the rest wait, drawn straight in.
pub const BUDGET: usize = 4;
/// The most the sprites hold, in bytes: past it a tower is drawn straight in.
pub const CAP: usize = 16 << 20;

struct Held {
    look: Spec,
    out: u32,
    sprite: Sprite,
    used: bool,
}

/// The kept sprites, by building. `straight` draws every tower straight in
/// instead, as the reference a kept frame is held to.
#[derive(Default)]
pub struct Kept {
    held: BTreeMap<usize, Held>,
    drawn: usize,
    bytes: usize,
    pub straight: bool,
    /// Heap the caller lets new sprites and the kept sea take (None: no bound).
    pub room: Option<usize>,
}

/// What of `s` the pixels of a finished tower read, but for the flicker tick a
/// sprite holds all seven of: its age as the stain reads it (facade.rs), and
/// its warmth as the rooms read it, which of its floors the share lights
/// (rooms.rs).
pub fn look(s: &Spec) -> Spec {
    let mut l = *s;
    l.age = super::facade::stain(s.age);
    l.state.warm = super::rooms::warm_floors(s);
    l.state.tick = 0;
    l
}

/// Whether tower `s` is finished, so it can be kept.
pub fn keeps(s: &Spec) -> bool {
    s.state.risen >= s.floors
}

impl Kept {
    /// Lay finished tower `s`, the middle of its footprint at (cu, cv), into `g`.
    pub fn lay(&mut self, g: &mut Gbuf, view: &View, s: &Spec, at: (i64, i64), deco: u64) {
        if !self.ready(view, s, at) {
            return super::tower::tower(g, view, s, at, deco);
        }
        if let Some(h) = self.held.get(&s.id) {
            h.sprite.lay(g, view.at(at.0, at.1, 0), s.state.tick);
        }
    }

    /// Whether finished tower `s` has its sprite for `view`, drawing it
    /// now if the frame budget and the cap allow; marked laid either way.
    pub fn ready(&mut self, view: &View, s: &Spec, at: (i64, i64)) -> bool {
        let fresh = self.held.get(&s.id).is_some_and(|h| h.look == look(s) && h.out == view.out);
        let roomy = self.room.is_none_or(|r| r >= 1 << 20);
        if !fresh && (self.straight || self.drawn >= BUDGET || self.bytes >= CAP || !roomy) {
            return false;
        }
        if !fresh {
            self.drawn += 1;
            let sprite = Sprite::new(view, s, view.at(at.0, at.1, 0), at);
            self.bytes += sprite.bytes();
            let old =
                self.held.insert(s.id, Held { look: look(s), out: view.out, sprite, used: false });
            self.bytes -= old.map_or(0, |h| h.sprite.bytes());
        }
        self.held.get_mut(&s.id).map(|h| h.used = true).is_some()
            && self.held.get(&s.id).is_some_and(|h| h.sprite.fits)
    }

    /// The sprite kept for building `id`.
    pub fn sprite(&self, id: usize) -> Option<&Sprite> {
        self.held.get(&id).map(|h| &h.sprite)
    }

    /// The bytes the kept sprites hold.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// End a frame: drop the sprites it did not lay, and open the budget.
    pub fn sweep(&mut self) {
        let bytes = &mut self.bytes;
        self.held.retain(|_, h| {
            let keep = core::mem::take(&mut h.used);
            if !keep {
                *bytes -= h.sprite.bytes();
            }
            keep
        });
        self.drawn = 0;
    }
}
