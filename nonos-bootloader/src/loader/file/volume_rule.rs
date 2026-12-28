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

//! Which answers of a kept volume root say the root itself went stale: the
//! stick was changed in the menu, or the firmware reports the media
//! changed. A stale root is dropped and the volume opened again
//! (volumes.rs); a file that is not there says nothing of the root. Pure, so
//! `boot_screen_proofs` holds it.

/// The bit UEFI sets on every error status.
pub const ERROR_BIT: usize = 1 << (usize::BITS - 1);

/// The error codes, past the error bit, of a volume whose root no longer
/// answers for its media: DEVICE_ERROR, VOLUME_CORRUPTED, NO_MEDIA and
/// MEDIA_CHANGED.
pub const STALE: [usize; 4] = [7, 10, 12, 13];

/// Whether `status` from a kept root means the root is stale.
pub fn stale(status: usize) -> bool {
    status & ERROR_BIT != 0 && STALE.contains(&(status & !ERROR_BIT))
}
