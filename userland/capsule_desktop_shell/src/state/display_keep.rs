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

//! The displays' arrangement, scales and accessibility as the policy store
//! keeps them, put
//! back on the compositor (server/display_replay.rs). Settings stores a
//! change once the compositor took it; the shell sends the compositor a kept
//! value when the store's value is new to it, and all of them again for a
//! compositor it has not told yet, so the arrangement survives a reboot and
//! a compositor restart. A value is never sent because the screen differs
//! from the store: a live change the store did not take stays as it is.

use nonos_policy_proto::display_access::DisplayAccess;
use nonos_policy_proto::displays::SCALES;
use nonos_policy_proto::Field;

/// How many fields there are.
pub const N: usize = 9;
/// The longest body: ACCESSIBILITY's five words.
pub const BODY_MAX: usize = 20;

/// The layout, the scale of each display, the accessibility of each display
/// (U8 fields).
pub const FIELDS: [Field; N] = [
    Field::DisplayLayout,
    Field::DisplayScale1,
    Field::DisplayScale2,
    Field::DisplayScale3,
    Field::DisplayScale4,
    Field::DisplayAccess1,
    Field::DisplayAccess2,
    Field::DisplayAccess3,
    Field::DisplayAccess4,
];

/// Whether `v` is a value field `i` may hold: mirror or extend for the
/// layout, one of the scales for a display, a filter, contrast and magnifier
/// the compositor has.
pub fn valid(i: usize, v: u8) -> bool {
    match i {
        0 => v <= 1,
        1..=4 => SCALES.contains(&v),
        5..=8 => DisplayAccess::unpack(v).is_some(),
        _ => false,
    }
}

/// The compositor body for field `i` holding `v`: OUTPUT_LAYOUT's mode,
/// OUTPUT_SCALE's display and quarters, or ACCESSIBILITY's display and four
/// values. None for a value it may not hold.
pub fn body(i: usize, v: u8) -> Option<([u8; BODY_MAX], usize)> {
    let mut b = [0u8; BODY_MAX];
    if !valid(i, v) {
        return None;
    }
    if i == 0 {
        b[..4].copy_from_slice(&u32::from(v).to_le_bytes());
        return Some((b, 4));
    }
    if i > 4 {
        let a = DisplayAccess::unpack(v)?;
        let words = [i as u32 - 5, a.filter, a.contrast, a.magnify, a.follow];
        for (at, w) in b.chunks_exact_mut(4).zip(words) {
            at.copy_from_slice(&w.to_le_bytes());
        }
        return Some((b, BODY_MAX));
    }
    b[..4].copy_from_slice(&(i as u32 - 1).to_le_bytes());
    b[4..8].copy_from_slice(&u32::from(v).to_le_bytes());
    Some((b, 8))
}
