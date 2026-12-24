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
//! How long the serve loop waits for a request while there is no network.
//! Kept free of the capsule so the host proofs run it.
//!
//! With no lease every idle turn only asks net.core whether one has come
//! (`connect_tick`), and asked every 400 ms that woke both capsules some
//! hundred and fifty times a minute for nothing. Offline the loop asks every
//! `OFFLINE_MS` instead; the turn that finds a lease is the turn it dials, and
//! from there the wait is the usual one.

/// The wait while the last turn found no lease.
pub const OFFLINE_MS: u64 = 2_000;

/// The wait for a loop that would otherwise wait `wait_ms`: `OFFLINE_MS`
/// while `offline`, else `wait_ms`.
pub fn wait(offline: bool, wait_ms: u64) -> u64 {
    if offline {
        OFFLINE_MS
    } else {
        wait_ms
    }
}
