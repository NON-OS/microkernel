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

//! `spawn_boot_splash` starts the boot splash capsule unless it is already
//! alive, when its feature is on.

#[cfg(feature = "nonos-capsule-boot-splash")]
pub(super) fn spawn_boot_splash() {
    use crate::userspace::capsule_boot_splash as c;
    if c::shared_state().is_alive() {
        return;
    }
    super::super::boot::capsule(
        "BOOT-SPLASH",
        "boot_splash",
        c::spawn_boot_splash_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-boot-splash"))]
pub(super) fn spawn_boot_splash() {}
