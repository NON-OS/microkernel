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

//! Which sender is the input router: the pid the registry gives
//! input_router now, never pid 0. OP_CURSOR_UPDATE and OP_IDLE_BLANK are
//! the router word on the pointer and on idleness, and answer no one else
//! (NKA-2026-133). Pure, so the host proofs hold it.

/// The name the input router registers under.
pub const ROUTER: &[u8] = b"input_router";

/// Whether `sender` is the router, given the pid the registry gives it.
pub fn admits(sender: u32, router: Option<u32>) -> bool {
    sender != 0 && router == Some(sender)
}
