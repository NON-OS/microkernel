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

//! How often the firmware's touchpad declarations are read again by a
//! controller that came up before there were any: a second at first,
//! doubling up to a minute, so a declaration published late still binds
//! the pad (setup/sequence/late.rs) and a machine with none costs a read
//! a minute at most.

/// The longest rest between two reads.
pub const LATE_REST_MAX_MS: u64 = 60_000;

/// The rest after `asks` reads that found nothing.
pub const fn late_rest_ms(asks: u32) -> u64 {
    let rest = 1_000u64 << if asks > 6 { 6 } else { asks };
    if rest > LATE_REST_MAX_MS {
        LATE_REST_MAX_MS
    } else {
        rest
    }
}
