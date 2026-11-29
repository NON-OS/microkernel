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

//! Which walking keys are down: one bit each, set on key-down and cleared
//! on key-up, so the figure walks exactly while a key is held.

use nonos_app_skeleton::{KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP};

use super::World;

pub const UP: u8 = 1;
pub const DOWN: u8 = 2;
pub const LEFT: u8 = 4;
pub const RIGHT: u8 = 8;

pub fn bit(code: u32) -> u8 {
    match code {
        KEY_UP => UP,
        KEY_DOWN => DOWN,
        KEY_LEFT => LEFT,
        KEY_RIGHT => RIGHT,
        c => match char::from_u32(c).map(|c| c.to_ascii_lowercase()) {
            Some('w') => UP,
            Some('s') => DOWN,
            Some('a') => LEFT,
            Some('d') => RIGHT,
            _ => 0,
        },
    }
}

impl World {
    /// The direction held, on screen: x right, y up.
    pub(super) fn heading(&self) -> (f32, f32) {
        let on = |b: u8| (self.held & b != 0) as i32 as f32;
        (on(RIGHT) - on(LEFT), on(UP) - on(DOWN))
    }
}

/// Walk `scene`'s figure toward `dir` for `dt` seconds, in steps of at most
/// a tenth of a second, so a slow frame covers the ground the time allowed
/// and no step is long enough to pass through a wall. True when it moved.
pub(super) fn walk_for(scene: &mut nonos_scene::Renderer, dir: (f32, f32), dt: f32) -> bool {
    let (mut left, mut moved) = (dt, false);
    while left > 0.0 {
        let step = left.min(0.1);
        moved |= scene.walk(dir.0, dir.1, step);
        left -= step;
    }
    moved
}
