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

use core::sync::atomic::{AtomicI64, Ordering};

use nonos_libc::{
    mk_surface_release, mk_thread_group, slice::into::surface_attach_into, SurfaceDescriptor,
};

use super::answer_rule::Owners;
use super::attach::SurfaceKernel;
use super::hand_back::ReleaseFence;
use crate::sw_blitter::Surface;

/// The real surface registry, through its two syscalls.
pub struct Kernel;

/// What the kernel answered the last attach it turned down: ENOMEM when its
/// table of surfaces is full, ENOTSUP when the map into this process failed
/// (surface_ops.rs map_err), both a want of memory.
static LAST_REFUSAL: AtomicI64 = AtomicI64::new(0);
const ENOMEM: i64 = -12;
const ENOTSUP: i64 = -95;

impl SurfaceKernel for Kernel {
    fn attach(&mut self, handle: u64) -> Option<Surface> {
        let mut desc = SurfaceDescriptor::default();
        let rc = surface_attach_into(handle, &mut desc);
        if rc <= 0 {
            LAST_REFUSAL.store(rc, Ordering::Relaxed);
            return None;
        }
        Some(Surface {
            base_va: rc as u64,
            stride: desc.stride,
            width: desc.width,
            height: desc.height,
            byte_len: desc.byte_len,
        })
    }

    fn release(&mut self, handle: u64) -> bool {
        mk_surface_release(handle) >= 0
    }

    fn short_of_memory(&self) -> bool {
        matches!(LAST_REFUSAL.load(Ordering::Relaxed), ENOMEM | ENOTSUP)
    }
}

impl ReleaseFence for Kernel {
    fn signal(&mut self, handle: u64) -> bool {
        nonos_libc::mk_surface_fence_release(handle) >= 0
    }
}

impl Owners for Kernel {
    /// The descriptor of a view of `handle` names its owner or, for one
    /// pinned from a guest, the supervisor of the guest. A view the cache holds
    /// already is answered from the record of the kernel, with no new mapping.
    fn owner(&mut self, handle: u64) -> Option<u32> {
        let mut desc = SurfaceDescriptor::default();
        (surface_attach_into(handle, &mut desc) > 0).then_some(desc.owner_pid)
    }

    fn release(&mut self, handle: u64) {
        let _ = mk_surface_release(handle);
    }

    /// MkThreadGroup: the sender itself when the kernel names no group.
    fn process_of(&mut self, sender: u32) -> u32 {
        let g = mk_thread_group(sender);
        u32::try_from(g).ok().filter(|&g| g != 0).unwrap_or(sender)
    }
}
