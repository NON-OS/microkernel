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
//! Keys that come to an app waiting with no window (idle.rs). The base
//! process of an app whose window closed waits there, alive, for the next
//! open; a key the input router hands it is taken off the inbox and not
//! acted on. A line says so, with how many have come and the pid the window
//! manager names in its "keys to" line, never which key or when: at the
//! first, the eighth and the sixty-fourth, so a few lines a boot at most.
//! A release kernel drops the line with the rest of the debug log. Pure, so
//! a host proof holds it.

/// Whether the `n`th key taken with no window open is said.
pub fn said_at(n: u32) -> bool {
    matches!(n, 1 | 8 | 64)
}
