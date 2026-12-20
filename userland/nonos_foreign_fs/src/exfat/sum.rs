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

//! The two checksums of exFAT: the boot checksum over the first eleven
//! sectors of the boot region, and the checksum of a directory entry set.
//! Each skips the bytes that change without the structure changing.

/// Over sectors 0 to 10, skipping VolumeFlags (106, 107) and
/// PercentInUse (112), which the volume updates in place.
pub(super) fn boot(region: &[u8]) -> u32 {
    region.iter().enumerate().fold(0u32, |s, (i, &b)| match i {
        106 | 107 | 112 => s,
        _ => s.rotate_right(1).wrapping_add(b as u32),
    })
}

/// Over every entry of a set, skipping the checksum field itself (bytes 2
/// and 3 of the first entry).
pub(super) fn set(entries: &[u8]) -> u16 {
    entries.iter().enumerate().fold(0u16, |s, (i, &b)| match i {
        2 | 3 => s,
        _ => s.rotate_right(1).wrapping_add(b as u16),
    })
}
