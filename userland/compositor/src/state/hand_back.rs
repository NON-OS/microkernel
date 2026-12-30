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

//! The release fence of a buffer taken off screen, signalled. The kernel
//! moves a surface's count only for a process that holds it mapped, and a
//! buffer is mapped here by the composite that draws it. One presented
//! wholly under an opaque layer and replaced before any composite was never
//! mapped, so it is mapped for the signal and let go again. Pure over the
//! kernel's calls, so the host proofs stand a kernel in.

use super::attach::SurfaceKernel;

/// The kernel's release count of a surface.
pub trait ReleaseFence {
    /// Move `handle`'s count on, waking its owner; false when refused.
    fn signal(&mut self, handle: u64) -> bool;
}

/// Hand `handle` back to its owner. `cached`: the attach cache maps it.
/// False when there was no memory to map it now: it stays held and is
/// asked again after the next frame. A surface that is gone is done with.
pub fn hand_back(k: &mut (impl SurfaceKernel + ReleaseFence), cached: bool, handle: u64) -> bool {
    if cached {
        k.signal(handle);
        return true;
    }
    if k.attach(handle).is_none() {
        return !k.short_of_memory();
    }
    k.signal(handle);
    k.release(handle);
    true
}
