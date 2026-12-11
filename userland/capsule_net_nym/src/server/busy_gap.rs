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

//! How often a busy serve loop makes room for the work that would otherwise
//! wait for an idle turn (NKA-2026-071). The directory fetch and the gateway
//! dial ran only when no request was waiting, so a client polling before the
//! first fetch kept net.nym from ever reaching a gateway, and every client
//! was refused. Pure, so the host proofs hold it.

/// The least time between two such turns taken from a busy loop.
pub const BUSY_GAP_MS: u64 = 1_000;

/// Whether a busy loop at `now` takes the turn, the last having been taken
/// at `last` (0 for never). A clock that went backwards takes it.
pub fn due(now: u64, last: u64) -> bool {
    last == 0 || now < last || now - last >= BUSY_GAP_MS
}
