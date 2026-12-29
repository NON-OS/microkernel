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

//! The time of day from the counter of the power chip and the offset macOS
//! keeps beside it. Both count 32768 to the second: the counter in bits 47:1
//! of its six bytes, the offset as a signed 48-bit number, and their sum is
//! the time since 1970.

use crate::spmi_read::{self, Bus, LEN};

const PER_SECOND: i64 = 1 << 15;
/// 1 January 2026 and 1 January 2100: a time outside them is no time.
const EARLIEST: i64 = 1_767_225_600;
const LATEST: i64 = 4_102_444_800;

/// Where the counter and the offset are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// The window of the SPMI controller.
    pub window: (u64, u64),
    /// The power chip on that bus.
    pub device: u8,
    pub counter: u16,
    pub offset: u16,
}

fn word(bytes: [u8; LEN]) -> u64 {
    bytes.iter().rev().fold(0, |v, &b| v << 8 | u64::from(b))
}

/// Milliseconds since 1970, or None when the two give no time of today.
pub fn unix_ms(counter: [u8; LEN], offset: [u8; LEN]) -> Option<u64> {
    let ticks = (word(counter) >> 1) as i64;
    let offset = (word(offset) << 16) as i64 >> 16;
    let now = ticks + offset;
    let sane = (EARLIEST * PER_SECOND..LATEST * PER_SECOND).contains(&now);
    sane.then(|| (now * 1000 / PER_SECOND) as u64)
}

/// The time, read over `bus`. The counter is read twice, since a carry could
/// pass between its bytes: the readings must be in order and under a second
/// apart.
pub fn read(bus: &mut impl Bus, c: &Clock) -> Option<u64> {
    let first = spmi_read::read(bus, c.device, c.counter)?;
    let offset = spmi_read::read(bus, c.device, c.offset)?;
    let second = spmi_read::read(bus, c.device, c.counter)?;
    let (before, now) = (unix_ms(first, offset)?, unix_ms(second, offset)?);
    now.checked_sub(before).is_some_and(|d| d < 1000).then_some(now)
}
