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

//! Walking the figure for a stretch of time: in short steps, and one key's
//! way for a tap owed or taken back (`taps`).

use super::held::{LEFT, RIGHT, UP};

/// The direction on screen one walking key goes, x right and y up.
pub fn toward(bit: u8) -> (f32, f32) {
    match bit {
        RIGHT => (1.0, 0.0),
        LEFT => (-1.0, 0.0),
        UP => (0.0, 1.0),
        _ => (0.0, -1.0),
    }
}

/// Walk `scene`'s figure toward `dir` for `dt` seconds, in steps of at most
/// a tenth of a second, so a slow frame covers the ground the time allowed
/// and no step is long enough to pass through a wall or past a place
/// unlogged. True when it moved.
pub(super) fn walk_for(scene: &mut nonos_scene::Renderer, dir: (f32, f32), dt: f32) -> bool {
    let (mut left, mut moved) = (dt, false);
    while left > 0.0 {
        let step = left.min(0.1);
        moved |= scene.walk(dir.0, dir.1, step);
        // Each step, so a slow frame's long walk cannot pass a place by.
        super::log::near(scene.spot(), scene.figure_at());
        left -= step;
    }
    moved
}
