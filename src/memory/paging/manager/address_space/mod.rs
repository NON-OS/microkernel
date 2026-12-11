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

//! The paging manager address-space lifecycle: create, kernel-half clone
//! and seeding, switch, scrub, leaf release, teardown and cleanup.

mod cleanup;
mod clone;
mod create;
mod kernel_half;
mod leaf_release;
mod scrub;
mod switch;
mod teardown;

pub(in crate::memory::paging::manager) use cleanup::free_taken;
pub(in crate::memory::paging::manager) use switch::load_root;
