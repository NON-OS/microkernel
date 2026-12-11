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

//! How long a connection may stay silent once nsh.front starts serving it
//! (NKA-2026-010). nsh.front serves one connection at a time, and the
//! handshake bound alone let a peer that connected and said nothing hold the
//! only session for 30 s, again and again. A client says hello as soon as it
//! connects; one that has not within HELLO_MS is closed. Pure, so
//! nsh_front_proofs holds it.

/// How long the first bytes may take, from the start of service.
pub const HELLO_MS: u64 = 5_000;

/// Whether a connection served since `since` that has `heard` nothing yet
/// is closed at `now`. A clock that steps back closes nothing.
pub fn silent_too_long(heard: bool, since: u64, now: u64) -> bool {
    !heard && now.saturating_sub(since) >= HELLO_MS
}
