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

//! The table work of the paging manager: table descent and allocation, leaf
//! install and removal in the running or a named address space, per-ASID
//! translation, and page and image-page unmapping.

mod descend;
mod install;
mod install_in_asid;
mod leaf_in_asid;
mod map;
mod map_in_asid;
mod remove;
mod remove_in_asid;
mod reprotect_bits;
mod reprotect_in_asid;
mod tables;
mod translate_in_asid;
mod unmap;
mod unmap_image;
mod unmap_in_asid;
