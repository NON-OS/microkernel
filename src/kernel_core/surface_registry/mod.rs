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

//! The surface registry: shared pixel surfaces with register, share, attach
//! and release, pins tied to mappings, fences, vsync, the attach map and
//! the kernel input ring.

pub mod attach_map;
mod dump;
pub mod fence;
mod handle;
#[cfg(feature = "input-probe-inject")]
pub mod inject;
pub mod input_ring;
pub mod pin;
pub mod release;
mod ring_math;
pub mod share;
mod space;
pub mod table;
pub mod types;
mod types_layout;
pub mod vsync;

pub use attach_map::lookup as lookup_attached_va;
pub use dump::dump_surface_accounting;
pub use fence::{forget_fence_waiter, release_fence, wait_fence};
pub use input_ring::{
    arm_input_waiter, clear_input_waiter, drain_input, input_diag, input_drains, input_seq,
    post_input, post_input_from, try_post_input,
};
pub use release::{release_owned_by_pid, release_surface};
pub use share::{attach_surface, share_surface};
pub(crate) use space::space_of;
pub use table::{lookup_owned, register_surface};
pub use types::{
    InputEvent, RegistryError, SurfaceDescriptor, SurfaceFormat, SurfaceHandle, SurfaceSid,
    MAX_PAGES_PER_SURFACE, PIXEL_BYTES,
};
pub use vsync::{vsync_period_ns, wait_for_vsync};
