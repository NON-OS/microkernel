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

//! The types of the pair: how many buffers, how long a draw may wait for one, and
//! the two buffers with the swapchain over them, empty until registered.

use nonos_app_skeleton::swap::Swap;

use super::super::reshape::Shape;
use super::super::scene_pixels::Pixels;

/// Double buffering, as the project chose for every window.
pub const BUFFERS: usize = 2;

/// How long a draw waits for the compositor to release a buffer: two
/// refreshes at 60 Hz. One that finds none in that time is owed (owed.rs)
/// and the next waits for none until a buffer is free again.
pub(super) const ACQUIRE_MS: u64 = 33;
pub(super) const EINVAL: i64 = -22;

/// How long a draw may wait for a buffer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Patience {
    /// Up to two refreshes, unless the last wait found none (ACQUIRE_MS).
    Fence,
    /// Not at all: a draw input made (a control lit under the pointer) is
    /// owed instead, so the serve loop goes on to the input behind it.
    Now,
}

pub struct Buffers {
    pub(super) px: [Pixels; BUFFERS],
    pub(super) handles: [u64; BUFFERS],
    /// The width, height and stride both are registered at.
    pub(super) shape: Shape,
    pub(super) swap: Option<Swap>,
    /// The last acquire found none free.
    pub(super) starved: bool,
}

impl Default for Buffers {
    fn default() -> Buffers {
        Buffers::empty()
    }
}

impl Buffers {
    /// No buffers: a window not shown yet.
    pub const fn empty() -> Buffers {
        Buffers {
            px: [Pixels::empty(), Pixels::empty()],
            handles: [0; BUFFERS],
            shape: (0, 0, 0),
            swap: None,
            starved: false,
        }
    }

    /// Two buffers of `bytes`; None, when the heap has no room for both.
    pub fn room(bytes: usize) -> Option<[Pixels; BUFFERS]> {
        Some([Pixels::with_room(bytes)?, Pixels::with_room(bytes)?])
    }
}
