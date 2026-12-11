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

//! The arithmetic of the start of a capsule, pure and naming nothing outside this
//! file so it extracts alone: what its manifest installs for what was asked,
//! and what of that lies past the process it is started for (bound.rs).

/// What a manifest installs when `requested` is asked of it: everything it
/// requires, and of what it may ask for, only what was granted.
pub(crate) fn installed_bits(required: u64, optional: u64, requested: u64) -> u64 {
    required | (optional & requested)
}

/// The bits of `child` past `parent` and the ambient set; zero when none.
pub(crate) fn beyond(child: u64, parent: u64, ambient: u64) -> u64 {
    child & !(parent | ambient)
}
