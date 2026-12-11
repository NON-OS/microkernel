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

//! The parts of open as they ship (file/open) short of the open itself,
//! which reaches the store: what an openat asks for, over the host guest,
//! and the flags as the build_open_flags of Linux takes them.

#[path = "../../../../capsule_linux/src/linux/file/open/asked.rs"]
mod asked;
#[path = "../../../../capsule_linux/src/linux/file/open/build_flags.rs"]
pub mod build_flags;

pub use asked::asked;
