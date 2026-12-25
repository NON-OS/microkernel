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

use super::layer::{Layer, MAX_LAYERS, MAX_LAYERS_PER_OWNER};
use super::refused::Refused;
use super::table::SceneTable;
use super::watch::Watch;

impl SceneTable {
    // A layer submitted the old way is its owner's one layer in its z band: a
    // resubmit in that band (a move, a resize, a new surface) replaces it and
    // keeps its place in the stack; only a raise changes that. A layer
    // submitted for the first time goes on top of its band, where the window
    // manager stacks a window it has just opened.
    //
    // It was one layer per process, whatever its band, so the desktop shell
    // could not hold its desktop under the windows and its menus and dock over
    // them: everything it drew sat in one band, under every window.
    //
    // A layer submitted by handle (submit_keyed.rs) is never the one replaced
    // here: a client that names its layers by handle and one that does not
    // keep to their own kind.
    pub fn submit(&mut self, layer: Layer) -> Result<(), Refused> {
        for slot in self.entries.iter_mut() {
            if slot.in_use && !slot.keyed && slot.owner_pid == layer.owner_pid && slot.z == layer.z
            {
                let (stack, cursor, content) = (slot.stack, slot.cursor, slot.content);
                let same = slot.surface_handle == layer.surface_handle;
                let watch = Watch::carried(slot.watch, layer.watch.asked, same);
                *slot =
                    Layer { stack, cursor, content, watch, window_id: 0, keyed: false, ..layer };
                return Ok(());
            }
        }
        self.place_new(Layer { window_id: 0, keyed: false, ..layer })
    }

    // A layer the table does not hold yet, on top of its band, within the
    // table's size and its owner's share.
    pub(super) fn place_new(&mut self, layer: Layer) -> Result<(), Refused> {
        if self.count >= MAX_LAYERS {
            return Err(Refused::Full);
        }
        let held = self.entries.iter().filter(|l| l.in_use && l.owner_pid == layer.owner_pid);
        if held.count() >= MAX_LAYERS_PER_OWNER {
            return Err(Refused::Full);
        }
        let stack = self.take_stack();
        for slot in self.entries.iter_mut() {
            if !slot.in_use {
                *slot = Layer { stack, ..layer };
                self.count += 1;
                return Ok(());
            }
        }
        Err(Refused::Full)
    }
}
