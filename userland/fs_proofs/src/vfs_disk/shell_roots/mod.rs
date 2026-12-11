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

//! The sealed list of release roots as the desktop shell keeps it, from
//! the capsule source (capsule_desktop_shell/src/state/roots), over the vfs
//! file table and block layer on the disk in memory: where the file lives,
//! and what a boot finds after a crash or a failure at each step of a write.

#[path = "../../../../capsule_desktop_shell/src/state/roots/files.rs"]
pub mod files;
#[path = "../../../../capsule_desktop_shell/src/state/roots/found.rs"]
pub mod found;
#[path = "../../../../capsule_desktop_shell/src/state/roots/keep.rs"]
pub mod keep;
#[path = "../../../../capsule_desktop_shell/src/state/roots/place.rs"]
pub mod place;
#[path = "../../../../capsule_desktop_shell/src/state/roots/seen.rs"]
pub mod seen;

mod model;
mod model_files;
mod tests_crash;
mod tests_fail;
mod tests_late;
mod tests_place;
