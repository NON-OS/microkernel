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

//! What the attach cache asks the kernel, and what a lookup answers.

use crate::sw_blitter::Surface;

/// The two surface calls the cache makes, so the host proofs can stand a
/// kernel in for the real one.
pub trait SurfaceKernel {
    /// Map `handle` (or find the mapping already held), or `None` when the
    /// kernel has no such surface.
    fn attach(&mut self, handle: u64) -> Option<Surface>;
    /// Drop this process view of and reference to `handle`; false when the
    /// kernel refused.
    fn release(&mut self, handle: u64) -> bool;
    /// Whether the last `attach` that answered `None` was turned down for
    /// want of memory, the kernel's table of surfaces full or the map into
    /// this process refused, and not because the surface is gone.
    fn short_of_memory(&self) -> bool {
        false
    }
}

/// What a lookup found.
#[derive(Clone, Copy)]
pub enum Attached {
    /// The surface is mapped; draw from it.
    Live(Surface),
    /// It was mapped here and its owner is gone: the mapping has been let
    /// go (the kernel frees the frames on that release) and the layer must
    /// be dropped now.
    Gone,
    /// It never attached. It may yet (the miss count decides).
    Missing,
    /// Every slot holds a surface a layer of the scene is drawn from, so
    /// this one was not mapped: nothing is mapped that is not tracked.
    NoRoom,
    /// The kernel had no memory to map it now. The window is not gone: it
    /// waits, is said to wait (short_note.rs), and is drawn once it maps.
    Short,
}
