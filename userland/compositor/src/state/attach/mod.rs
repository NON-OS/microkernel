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

//! The surfaces the compositor has mapped, by handle.
//!
//! A mapping is trusted only while the kernel still knows the surface. When
//! the owner of a window exits without a scene remove (a crash, a kill, a guest
//! that ends), the kernel drops the slot of the surface and keeps its frames as
//! an orphan until every other holder releases them. A cache answering
//! from its own copy of the mapping for good would never reap the dead
//! window, which would stay drawn, and without the kernel keeping such
//! frames every composite over it would read pages handed to someone else,
//! showing as tiles of other pictures where the window had been. Each lookup
//! asks the kernel first (an attach the kernel already holds is answered
//! from its record, with no new mapping and no new reference); a handle
//! whose surface is gone is released at once, which frees the orphan, and
//! reported gone so its layer goes too.

use crate::sw_blitter::Surface;

mod answer;
mod let_go;
pub mod short_note;

pub use answer::{Attached, SurfaceKernel};

/// One mapping per layer the scene can hold (scene/layer.rs MAX_LAYERS), so
/// a full scene never leaves a layer unmapped. A mapping is a view of the
/// owner frames: page tables here, no copy of the pixels.
pub const MAX_ATTACH: usize = 64;
const EMPTY: Surface = Surface { base_va: 0, stride: 0, width: 0, height: 0, byte_len: 0 };

#[derive(Clone, Copy, Default)]
struct Slot {
    handle: u64,
    surface: Surface,
    in_use: bool,
    /// When this slot last answered a lookup, for eviction.
    used: u64,
}

pub struct AttachCache {
    slots: [Slot; MAX_ATTACH],
    clock: u64,
    /// The slot the next sweep looks at first.
    swept: usize,
    /// Windows the last composite could not map for want of memory.
    pub short: usize,
    /// Whether the log was told that windows wait for memory.
    pub said_short: bool,
}

impl AttachCache {
    pub const fn new() -> Self {
        Self {
            slots: [Slot { handle: 0, surface: EMPTY, in_use: false, used: 0 }; MAX_ATTACH],
            clock: 0,
            swept: 0,
            short: 0,
            said_short: false,
        }
    }

    /// Whether `handle` is mapped here now, asking nothing of the kernel.
    pub fn holds(&self, handle: u64) -> bool {
        handle != 0 && self.slots.iter().any(|s| s.in_use && s.handle == handle)
    }

    /// Look `handle` up for a composite. `in_scene` holds the handles the
    /// scene layers are drawn from. A full cache makes room by letting go
    /// of the least recently used mapping no layer is drawn from, and maps
    /// nothing when there is none, rather than map such a surface afresh on
    /// every composite without keeping it, a mapping leaked each frame.
    pub fn lookup(
        &mut self,
        handle: u64,
        in_scene: &[u64],
        kernel: &mut impl SurfaceKernel,
    ) -> Attached {
        if handle == 0 {
            return Attached::Missing;
        }
        self.clock += 1;
        if let Some(i) = self.slots.iter().position(|s| s.in_use && s.handle == handle) {
            let Some(surface) = kernel.attach(handle) else {
                // the project exited. The kernel keeps this process attach
                // record, and the orphaned frames, until it is released: let
                // go now, or the memory of the window is never freed.
                let _ = kernel.release(handle);
                self.slots[i] = Slot::default();
                return Attached::Gone;
            };
            self.slots[i].surface = surface;
            self.slots[i].used = self.clock;
            return Attached::Live(surface);
        }
        let Some(free) = self.room(in_scene, kernel) else {
            return Attached::NoRoom;
        };
        let Some(surface) = kernel.attach(handle) else {
            return match kernel.short_of_memory() {
                true => Attached::Short,
                false => Attached::Missing,
            };
        };
        self.slots[free] = Slot { handle, surface, in_use: true, used: self.clock };
        Attached::Live(surface)
    }
}

impl Default for AttachCache {
    fn default() -> Self {
        Self::new()
    }
}
