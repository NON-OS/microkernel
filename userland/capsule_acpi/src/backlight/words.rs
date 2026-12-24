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
pub(crate) const REFUSED: &[u8] =
    b"screen brightness: the firmware refused the new level (_BCM); the screen stays as bright as it was";
/// A level asked while a display driver drives the panel (F-96): _BCM is
/// left alone, so the two never set one backlight against each other.
pub(crate) const DRIVEN: &[u8] =
    b"screen brightness: a display driver runs this screen, so the firmware's control (_BCM) is left to it; nothing is changed here";
/// A display notice the brightness keys do not cover, the hexadecimal
/// value between the two.
pub(crate) const NOTICE: &[u8] = b"screen: the firmware sent a display notice (";
pub(crate) const NOTICE_END: &[u8] = b") that the display driver answers; nothing is done here";
pub(crate) const ASKED: &[u8] = b"% asked of the firmware";
