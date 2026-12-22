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

//! The attach cache letting mappings go: the least recently used one no
//! layer is drawn from, when a new one needs its slot; one a sweep finds
//! the kernel no longer has, round the cache a slot a call; and one its
//! layer forgot.

use super::{AttachCache, Slot, SurfaceKernel, MAX_ATTACH};

impl AttachCache {
    /// A free slot, or one made free by letting go of the least recently
    /// used mapping that no layer in `in_scene` is drawn from.
    pub(super) fn room(
        &mut self,
        in_scene: &[u64],
        kernel: &mut impl SurfaceKernel,
    ) -> Option<usize> {
        if let Some(i) = self.slots.iter().position(|s| !s.in_use) {
            return Some(i);
        }
        let i = (0..MAX_ATTACH)
            .filter(|&i| !in_scene.contains(&self.slots[i].handle))
            .min_by_key(|&i| self.slots[i].used)?;
        let _ = kernel.release(self.slots[i].handle);
        self.slots[i] = Slot::default();
        Some(i)
    }

    /// Let go of a mapping no layer in `in_scene` is drawn from once the
    /// kernel no longer has its surface, asking the kernel of one such slot
    /// a call, round the cache. A window that takes new buffers (a resize)
    /// lets its old ones go after the compositor shows the new; the one not
    /// on screen then was still mapped here, and its frames kept for this
    /// process, until the cache filled: a whole buffer held for every
    /// resize. True when one was let go.
    pub fn sweep_one(&mut self, in_scene: &[u64], kernel: &mut impl SurfaceKernel) -> bool {
        for _ in 0..MAX_ATTACH {
            let i = self.swept % MAX_ATTACH;
            self.swept = (i + 1) % MAX_ATTACH;
            let slot = self.slots[i];
            if !slot.in_use || in_scene.contains(&slot.handle) {
                continue;
            }
            if kernel.attach(slot.handle).is_some() {
                return false;
            }
            let _ = kernel.release(slot.handle);
            self.slots[i] = Slot::default();
            return true;
        }
        false
    }

    /// Let go of `handle`; false when the kernel refused the release. The
    /// slot goes either way: a refusal means this process holds no reference
    /// any more, and a slot kept for it would serve a dead mapping the next
    /// time the handle number came round.
    pub fn forget(&mut self, handle: u64, kernel: &mut impl SurfaceKernel) -> bool {
        let mut released = true;
        for slot in self.slots.iter_mut() {
            if slot.in_use && slot.handle == handle {
                released &= kernel.release(handle);
                *slot = Slot::default();
            }
        }
        released
    }
}
