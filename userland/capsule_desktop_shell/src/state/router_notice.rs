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
//! Which router frame is its notice that a Bluetooth device paired without
//! authentication was refused on the secure path, rather than an
//! event: the envelope's flags say so (capsule_input_router
//! protocol/delivery.rs NOTICE_UNPROVEN). Held to the router's frames by
//! input_proofs.

pub const NOTICE_UNPROVEN: u16 = 1;

/// Whether `frame`, a delivery from the router, is that notice.
pub fn is_notice(frame: &[u8]) -> bool {
    frame.get(6..8).is_some_and(|f| u16::from_le_bytes([f[0], f[1]]) == NOTICE_UNPROVEN)
}

/// The router's auto-lock notice: its auto-lock time passed with no input.
pub const NOTICE_IDLE_LOCK: u16 = 2;

pub fn is_idle_lock(frame: &[u8]) -> bool {
    frame.get(6..8).is_some_and(|f| u16::from_le_bytes([f[0], f[1]]) == NOTICE_IDLE_LOCK)
}

/// The router gave up held keys: the focus was not known within its hold.
pub const NOTICE_KEYS_GIVEN_UP: u16 = 3;

pub fn is_keys_given_up(frame: &[u8]) -> bool {
    frame.get(6..8).is_some_and(|f| u16::from_le_bytes([f[0], f[1]]) == NOTICE_KEYS_GIVEN_UP)
}

/// How many keys the notice says were given up since the last, and in all.
pub fn keys_given_up(frame: &[u8]) -> (u32, u32) {
    let word = |at: usize| {
        frame.get(at..at + 4).map_or(0, |w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
    };
    (word(12), word(16))
}

/// Whether the `n`th such notice is said: the first, the eighth and the
/// sixty-fourth, a few lines a boot at most.
pub fn keys_said_at(n: u32) -> bool {
    matches!(n, 1 | 8 | 64)
}
