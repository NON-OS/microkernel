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
//! A reply's status, and why a packet was refused.

pub const E_OK: i32 = 0;
/// The request did not read whole.
pub const E_BAD: i32 = -1;
/// The caller lacks the capability the request needs.
pub const E_PERM: i32 = -2;
/// This build names no lab, or the lab card's driver is not running.
pub const E_NO_LAB: i32 = -3;
/// Every socket is taken.
pub const E_FULL: i32 = -4;
/// Not a handle the caller holds, or not open for what it asked.
pub const E_HANDLE: i32 = -5;
/// The packet was refused; the reply body is the reason, one byte
/// (REASON_*).
pub const E_REFUSED: i32 = -6;
/// Over the send rate; ask again later.
pub const E_RATE: i32 = -7;
/// Nothing yet: no frame to take, or the destination's hardware address
/// is being asked for.
pub const E_AGAIN: i32 = -8;
/// The card's driver did not take the frame.
pub const E_IO: i32 = -9;
/// The privacy band would not show the raw network mark, so nothing opens.
pub const E_INDICATOR: i32 = -10;

pub const REASON_MALFORMED: u8 = 1;
pub const REASON_SHAPE: u8 = 2;
pub const REASON_SOURCE: u8 = 3;
pub const REASON_DESTINATION: u8 = 4;
pub const REASON_PROTOCOL: u8 = 5;
