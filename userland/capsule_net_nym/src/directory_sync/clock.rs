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

//! Whether the clock can judge a certificate at all, asked before a TLS
//! session is dialled. A chain is checked against the clock, so a clock
//! that was never set, or that reads a time before this system was made,
//! cannot tell a current certificate from one that expired years ago. Off
//! Direct no time server is asked (NTP would leave in the clear), so there
//! is no trusted time to wait for: such a clock is refused, in words, and
//! the session is tried again when the caller next tries.

/// No certificate this system accepts was checked before this time, as
/// `YYYYMMDDhhmmss`: 2026-01-01, before this release was made. A clock that
/// reads earlier is wrong, whatever certificate it would pass.
pub const FLOOR: u64 = 20260101000000;

/// Why the clock cannot judge a certificate at `now`, in words; None when
/// it can.
pub fn refusal(now: u64) -> Option<&'static [u8]> {
    if now == 0 {
        Some(b"the clock isn't set, so the certificate can't be checked")
    } else if now < FLOOR {
        Some(b"the clock reads a time before this system was made, so the certificate can't be checked")
    } else {
        None
    }
}
