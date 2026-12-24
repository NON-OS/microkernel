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

//! What a battery's _BIF or _BIX reports oddly, in words a person reads:
//! no full charge or design capacity given, a full charge well past what it
//! was made to hold, or a low level above its warning level; and from its
//! _BST, a rate not given while it charges or drains; and from either, a
//! value no battery has (`nonos_aml::power::MOST`). Each is a bit
//! of `Battery::told`, said once per battery (`bst_told`). Pure: the host
//! proofs mount this file as it is.

use nonos_aml::power::{impossible_info, impossible_status, BatteryInfo, BatteryStatus};

pub(crate) const FULL_UNKNOWN: u8 = 1 << 2;
pub(crate) const DESIGN_UNKNOWN: u8 = 1 << 3;
pub(crate) const OVERFULL: u8 = 1 << 4;
pub(crate) const LEVELS: u8 = 1 << 5;
pub(crate) const RATE_UNKNOWN: u8 = 1 << 6;
pub(crate) const IMPOSSIBLE: u8 = 1 << 7;
pub(crate) const ALL: [u8; 6] =
    [FULL_UNKNOWN, DESIGN_UNKNOWN, OVERFULL, LEVELS, RATE_UNKNOWN, IMPOSSIBLE];

fn given(v: Option<u32>) -> Option<u32> {
    v.filter(|v| *v != 0)
}

/// The odd things `i` reports, as bits.
pub(crate) fn odd(i: &BatteryInfo) -> u8 {
    let (full, design) = (given(i.last_full), given(i.design_capacity));
    let mut bits = 0;
    if full.is_none() {
        bits |= FULL_UNKNOWN;
    }
    if design.is_none() {
        bits |= DESIGN_UNKNOWN;
    }
    // A new battery may hold a little past its design: a tenth more is odd.
    if let (Some(f), Some(d)) = (full, design) {
        if u64::from(f) * 10 > u64::from(d) * 11 {
            bits |= OVERFULL;
        }
    }
    if let (Some(w), Some(l)) = (i.warning, i.low) {
        if l > w {
            bits |= LEVELS;
        }
    }
    if impossible_info(i) {
        bits |= IMPOSSIBLE;
    }
    bits
}

/// The odd things `s` reports, as bits: a battery that charges or drains
/// with no rate, or a rate of 0, gives no time to empty or to full. One
/// that does neither has no rate to give. A remaining charge or a rate no
/// battery has gives no time either.
pub(crate) fn odd_status(s: &BatteryStatus) -> u8 {
    let moving = s.charging || s.discharging;
    let mut bits = 0;
    if moving && s.rate.filter(|r| *r > 0).is_none() {
        bits |= RATE_UNKNOWN;
    }
    if impossible_status(s) {
        bits |= IMPOSSIBLE;
    }
    bits
}

/// The sentence for one bit of `odd` or `odd_status`.
pub(crate) fn words(bit: u8) -> &'static [u8] {
    match bit {
        FULL_UNKNOWN => {
            b"Battery: the firmware does not say how much it holds when full, so its charge in percent may be wrong"
        }
        DESIGN_UNKNOWN => b"Battery: the firmware does not say how much it was made to hold",
        OVERFULL => {
            b"Battery: the firmware says it holds more when full than it was made to, so its charge in percent may be off"
        }
        LEVELS => {
            b"Battery: the firmware puts its low level above its warning level, so a low charge may be called critical before it is called low"
        }
        RATE_UNKNOWN => {
            b"Battery: the firmware does not say how fast it charges or drains, so the time left is not known"
        }
        IMPOSSIBLE => {
            b"Battery: the firmware reports an impossible value, a capacity or a rate no battery has, so no time left is shown"
        }
        _ => b"",
    }
}
