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

//! The DMA syscalls: `sys_dma_map` and `sys_dma_unmap` for driver buffers,
//! and surface import and unimport, with their errno mapping.

mod errno;
mod import;
mod map;
mod unmap;

pub use import::{sys_dma_import_surface, sys_dma_unimport_surface};
pub use map::sys_dma_map;
pub use unmap::sys_dma_unmap;
