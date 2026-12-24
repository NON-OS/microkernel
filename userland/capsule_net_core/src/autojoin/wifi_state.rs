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

//! The Wi-Fi state the bar shows with no lease bound, kept as one byte so
//! net.core OP_WIFI answers it at once and never asks the driver while it
//! serves: autojoin sets it where it already looks at the card (`ready`,
//! `attempt`, `look`). It never holds a network name or an address.

use core::sync::atomic::{AtomicU8, Ordering};

/// Not known yet: no pass has looked.
pub const UNKNOWN: u8 = 0;
/// No Wi-Fi card has started.
pub const NO_CARD: u8 = 1;
/// Off, by the Settings Wi-Fi switch or the card's own radio switch.
pub const OFF: u8 = 2;
/// The card is up and not joined to a network.
pub const SEARCHING: u8 = 3;
/// A join is underway.
pub const JOINING: u8 = 4;
/// Joined to a network.
pub const JOINED: u8 = 5;

static STATE: AtomicU8 = AtomicU8::new(UNKNOWN);

/// What a look at a card says: whether one was found, whether Settings or
/// its own switch has the radio off, and whether it is joined, when known.
pub fn of(card: bool, setting_off: bool, switch_off: bool, joined: Option<bool>) -> Option<u8> {
    Some(match (card, setting_off || switch_off, joined) {
        (false, _, _) => NO_CARD,
        (true, true, _) => OFF,
        (true, false, Some(true)) => JOINED,
        (true, false, Some(false)) => SEARCHING,
        (true, false, None) => return None,
    })
}

pub fn set(state: u8) {
    STATE.store(state, Ordering::Relaxed);
}

/// The byte OP_WIFI answers.
pub fn now() -> u8 {
    STATE.load(Ordering::Relaxed)
}
