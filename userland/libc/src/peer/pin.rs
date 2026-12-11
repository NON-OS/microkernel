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

//! The pages of a guest pinned as a surface, and given up again.

use crate::surface_registry::SurfaceDescriptor;
use crate::syscall::{call_raw, N_MK_PEER_PIN, N_MK_PEER_UNPIN};

/// Pin the pages of a guest this process supervises that `desc` names, its
/// `base_va` a guest address on a page boundary, as a surface the guest
/// group owns, shared read-only with `reader`, the compositor, and, when
/// not zero, `scanout`, a display driver. Returns the handle of the surface, or
/// a negative errno: EINVAL for a shape or a page not mapped for the guest,
/// EPERM for a reader that is neither, an executable page or a frame
/// another surface or a device holds, ENOMEM when this process guests
/// hold 16 surfaces already (src/kernel_core/surface_registry/pin/pin_rule.rs).
pub fn mk_peer_pin(pid: u32, desc: &SurfaceDescriptor, reader: u32, scanout: u32) -> i64 {
    let desc = desc as *const SurfaceDescriptor as u64;
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_PEER_PIN, [pid as u64, desc, reader as u64, scanout as u64, 0, 0]) }
}

/// Give up a surface `mk_peer_pin` made for guest `pid`: nobody attaches it
/// again; a view already mapped keeps its frames until that reader lets go.
pub fn mk_peer_unpin(pid: u32, handle: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_PEER_UNPIN, [pid as u64, handle, 0, 0, 0, 0]) }
}

/// The sid MkSurfaceFenceWait names a pinned surface by: its slot, the
/// the high word of handle (src/kernel_core/surface_registry/handle.rs).
pub fn pin_sid(handle: u64) -> u64 {
    handle >> 32
}
