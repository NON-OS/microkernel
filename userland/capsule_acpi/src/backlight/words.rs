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

//! The screen brightness lines in words a person reads. Pure: the host
//! proofs mount this file as it is.

pub(crate) const BACKLIGHT: &[u8] = b"screen brightness ";
pub(crate) const NO_LEVELS: &[u8] =
    b": its brightness levels (_BCL) do not read; its brightness is not changed";
pub(crate) const LEVELS: &[u8] = b" brightness levels, now at level ";
pub(crate) const NOW_UNKNOWN: &[u8] = b" brightness levels, the current one not read";
pub(crate) const REFUSED: &[u8] = b"screen brightness: the firmware refused the new level (_BCM)";
pub(crate) const ASKED: &[u8] = b"% asked of the firmware";
