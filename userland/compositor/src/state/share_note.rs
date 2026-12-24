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

//! Whether to tell the person that a program reached its share of the
//! scene (scene/layer.rs MAX_LAYERS_PER_OWNER) and was refused a window:
//! once when it reaches it, not again on each window it asks for while it
//! stays there, nor on each move of a window it holds. A program seen under
//! its share again is told anew the next time it reaches it. Pure:
//! desktop_proofs.

use super::scene::MAX_LAYERS_PER_OWNER;

/// Programs told and not seen under their share since; the oldest is
/// forgotten when a ninth is told.
const ROOM: usize = 8;

#[derive(Default)]
pub struct ShareNote {
    told: [u32; ROOM],
    next: usize,
}

impl ShareNote {
    /// Whether a layer of `pid` refused while it held `held` layers is to be
    /// told now: at its share and not told since it was last under it. A
    /// refusal with room left in its share (the whole scene full) is not the
    /// program's share and is not told here.
    pub fn due(&self, pid: u32, held: usize) -> bool {
        pid != 0 && held >= MAX_LAYERS_PER_OWNER && !self.told.contains(&pid)
    }

    /// `pid` was told: not again until it is seen under its share.
    pub fn told(&mut self, pid: u32) {
        if pid == 0 || self.told.contains(&pid) {
            return;
        }
        self.told[self.next] = pid;
        self.next = (self.next + 1) % ROOM;
    }

    /// A layer of `pid` taken while it held `held`: one taken under its
    /// share (a new window), and it is told again the next time it reaches
    /// it; a move of a window it holds at its share changes nothing.
    pub fn placed(&mut self, pid: u32, held: usize) {
        if held < MAX_LAYERS_PER_OWNER {
            self.told.iter_mut().filter(|p| **p == pid).for_each(|p| *p = 0);
        }
    }
}
