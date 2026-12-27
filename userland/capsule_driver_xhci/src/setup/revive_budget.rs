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
//! How many times a failed controller is brought back. A few tries in a row
//! are made, and a controller that keeps failing is let be rather than reset
//! forever; once it has been left alone for a rest (it ran that long, or sat
//! dead that long) the count starts over, so a controller that fails now and
//! then over a long run is never given up for good.

/// Revivals tried in a row before the controller is let be for a rest.
pub(crate) const MAX_REVIVALS: u8 = 3;

/// How long after the last revival tried the count starts over.
pub(crate) const REVIVE_REST_MS: u64 = 60_000;

/// The revivals counted against this attempt: none once the controller has
/// `rested` since the last one, else all tried so far.
pub(crate) const fn counted(revivals: u8, rested: bool) -> u8 {
    if rested {
        0
    } else {
        revivals
    }
}

/// Whether another revival is tried with `counted` already behind it.
pub(crate) const fn may_revive(counted: u8) -> bool {
    counted < MAX_REVIVALS
}
