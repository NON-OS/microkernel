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

//! The drive service (capsule_drives) comes up with the desktop's services,
//! in a development image that names it: Files asks it for the plugged-in
//! stick's card.

#[cfg(feature = "nonos-capsule-drives")]
pub(super) fn spawn() {
    use crate::userspace::capsule_drives as c;
    super::boot::capsule("DRIVES", "drives", c::spawn_drives_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-drives"))]
pub(super) fn spawn() {}
