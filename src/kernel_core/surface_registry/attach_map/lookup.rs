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

//! `lookup`: the base address and length of a process first attach of
//! a surface handle, if any.

use crate::kernel_core::surface_registry::attach_map::state::ATTACHES;
use crate::kernel_core::surface_registry::types::SurfaceHandle;

pub fn lookup(pid: u32, handle: SurfaceHandle) -> Option<(u64, u64)> {
    let v = ATTACHES.lock();
    v.iter().find(|r| r.pid == pid && r.handle == handle).map(|r| (r.base_va, r.byte_len))
}
