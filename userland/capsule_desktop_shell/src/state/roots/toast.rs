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

//! The toasts of the kept release roots: shown where the person loses
//! something, each telling truly what the restart does. A toast holds
//! `TOAST_TEXT_MAX` bytes.

use nonos_lock::roots_wire::E_IO;

use super::keep::Fail;

/// No list is written this boot: an enrol ends, and a removal undoes, at
/// the restart.
pub const UNSAVED_BOOT: &[u8] = b"Release root changes this boot undo at restart";
pub const NOT_SAVED: &[u8] = b"New release roots not saved; they end at restart";
pub const REMOVAL_WAITS: &[u8] = b"A removed root returns at restart until saved";
pub const SHUT: &[u8] = b"Release apps cannot be enrolled this boot";

/// The toast for a newer list not on the disk: a root removed since the
/// list on the disk comes back at the restart, and is said first.
pub fn not_saved(removal_waits: bool) -> &'static [u8] {
    if removal_waits {
        REMOVAL_WAITS
    } else {
        NOT_SAVED
    }
}

/// The toast for a write that failed. A record that was not handed over
/// ends the writes of the boot, and no later change is told again, so the
/// toast covers every change of the boot, a removal made later included.
pub fn write_failed(fail: Fail, removal_waits: bool) -> &'static [u8] {
    if fail == Fail::Stranger {
        UNSAVED_BOOT
    } else {
        not_saved(removal_waits)
    }
}

/// The toast for a hand-over the keyring answered with `status`, none when
/// the boot is settled on it. The kernel could not derive its seal key
/// (`E_IO`): enrolment of release apps is shut, and with no root restored
/// none can be removed. Otherwise nothing is written this boot.
pub fn handed(status: i32, taken: bool) -> Option<&'static [u8]> {
    match (taken, status) {
        (true, _) => None,
        (false, E_IO) => Some(SHUT),
        (false, _) => Some(UNSAVED_BOOT),
    }
}
