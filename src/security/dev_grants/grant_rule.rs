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

//! The arithmetic of `nonos dev grant`, pure and naming nothing outside this
//! file so it extracts alone: a person grants an app one capability at a
//! time, as they read it, only one the ceiling of its tag holds, and what the app
//! is granted never passes that ceiling.

/// What one grant may give, each a capability as a person reads it
/// (userland/nonos_dev/src/words.rs, which its tests hold to this list):
/// running, system services, its own files, files the person chooses, the
/// network, a window (the four graphics bits), the keyboard and mouse,
/// randomness, starting programs and the debug console.
pub(crate) const UNITS: [u64; 10] = [
    (1 << 0) | (1 << 4),
    1 << 3,
    1 << 6,
    1 << 40,
    1 << 2,
    0xF << 11,
    1 << 36,
    1 << 29,
    1 << 44,
    1 << 8,
];

/// Whether `unit` is one of the list.
pub(crate) fn listed(unit: u64) -> bool {
    unit == UNITS[0]
        || unit == UNITS[1]
        || unit == UNITS[2]
        || unit == UNITS[3]
        || unit == UNITS[4]
        || unit == UNITS[5]
        || unit == UNITS[6]
        || unit == UNITS[7]
        || unit == UNITS[8]
        || unit == UNITS[9]
}

/// Whether `unit` may be asked for an app whose tag binds `ceiling`: one
/// capability of the list, and one the ceiling holds whole.
pub(crate) fn may_ask(ceiling: u64, unit: u64) -> bool {
    listed(unit) && ceiling & unit == unit
}

/// What the app is granted once the person confirms `unit` on top of
/// `granted`: the unit added, and nothing outside the ceiling.
pub(crate) fn after_grant(ceiling: u64, granted: u64, unit: u64) -> u64 {
    (granted | unit) & ceiling
}
