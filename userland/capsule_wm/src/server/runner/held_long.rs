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
//! A request that held the window manager past what the input router waits
//! for an answer. The router asks the focus at each key press and waits up
//! to 150 ms; a key whose question goes unanswered is held, and given up
//! once held 400 ms. A request whose handling and focus notices took longer
//! than the router waits is said on the debug log with its op, its sender
//! and the time: at the first, the eighth and the sixty-fourth, so a few
//! lines a boot at most. Pure, so a host proof holds it.

/// What the input router waits for an answer (its GUI_CALL_TIMEOUT_MS).
pub const ROUTER_WAITS_MS: u64 = 150;

/// Whether a request handled in `ms` held the router past its wait.
pub fn held_long(ms: u64) -> bool {
    ms >= ROUTER_WAITS_MS
}

/// Whether the `n`th such request is said.
pub fn said_at(n: u32) -> bool {
    matches!(n, 1 | 8 | 64)
}
