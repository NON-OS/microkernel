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
//! the slice forms of libc (libc/src/slice),
//! mounted over a stand-in for `call_raw` that records each call and can
//! write what the kernel would.

pub mod broker;
pub mod slice;
pub mod surface_registry;
pub mod syscall;
mod tests;
mod tests_args;
mod tests_broker;
mod tests_debug;
mod tests_into;
mod tests_kept_roots;
mod tests_out;
mod tests_spawn;
mod tests_spawn_release;
mod tests_surface;
mod tests_wire;
