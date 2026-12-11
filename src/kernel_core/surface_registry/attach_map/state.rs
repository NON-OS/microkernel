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

//! `AttachRecord` (pid, surface handle, base address, length) and the
//! locked `ATTACHES` list that holds them.

extern crate alloc;

use alloc::vec::Vec;
use spin::Mutex;

use crate::kernel_core::surface_registry::types::SurfaceHandle;

#[derive(Clone, Copy)]
pub(super) struct AttachRecord {
    pub pid: u32,
    pub handle: SurfaceHandle,
    pub base_va: u64,
    pub byte_len: u64,
}

pub(super) static ATTACHES: Mutex<Vec<AttachRecord>> = Mutex::new(Vec::new());
