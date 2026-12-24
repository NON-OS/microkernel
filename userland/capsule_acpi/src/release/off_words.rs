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

//! What this release leaves off, in words a person reads (`rule::Off`):
//! said once at start, and again when firmware or a driver asks for it.
//! Pure: the host proofs mount it.

/// At start, in a power-only build.
pub(crate) const HOTPLUG_AT_START: &[u8] = b"Hot plug is off in this release: a device added \
    or removed while the machine runs is not looked at until the next start";
pub(crate) const WAKE_AT_START: &[u8] = b"Runtime wake is off in this release: drivers cannot \
    put a device to sleep while the machine runs and have it woken when it is needed";
/// "Hot plug is off in this release: the firmware said a device under ",
/// the path, then the end.
pub(crate) const HOTPLUG_ASKED: [&[u8]; 2] = [
    b"Hot plug is off in this release: the firmware said a device under ",
    b" came, went or is to be taken out, and it is left as it was until the next start",
];
/// "Runtime wake is off in this release: ", the path, then the end.
pub(crate) const WAKE_ASKED: [&[u8]; 2] =
    [b"Runtime wake is off in this release: ", b" asked to be woken, and nothing is done"];
pub(crate) const WAKE_REFUSED: &[u8] = b"Runtime wake is off in this release: a driver asked \
    to change a device's power, and was refused";
