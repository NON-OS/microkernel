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

//! A keyboard that reset: it sends its self-test pass, 0xAA, and no key is
//! down on it any more, but the breaks of the keys it held never come. Scan
//! set 1 also uses 0xAA as the break of Left Shift, so 0xAA between keys
//! with Left Shift not held is the reset, and every key held is let go
//! with the code it went down with, the modifiers with it. One with Left
//! Shift held is that key's break, read as before.

use super::counters::Counters;
use super::drainer::Drainer;
use super::prefix::Prefix;
use crate::constants::KBD_BAT_OK;
use crate::keymap;
use crate::keymap::set1::KEYCODE_LSHIFT;
use crate::keymap::translate::Translated;

/// The most keys held at once (nonos_keymap::HeldKeys).
const MAX_HELD: usize = 16;

/// Whether `byte` is a reset's self-test pass rather than a key's byte.
pub(super) fn reset_seen(drainer: &Drainer, byte: u8) -> bool {
    byte == KBD_BAT_OK
        && drainer.prefix == Prefix::IDLE
        && drainer.held.code(KEYCODE_LSHIFT).is_none()
}

/// Let every held key go, each posted as its release. A release the queue
/// refuses is let go here all the same, and counted and said as dropped.
pub(super) fn let_go_all(drainer: &mut Drainer, counters: &mut Counters) {
    for _ in 0..MAX_HELD {
        let Some(keycode) = drainer.held.keys().next() else { break };
        let t = Translated { keycode, is_release: true, keypad: false };
        let caps = drainer.caps();
        let posted = keymap::publish(t, drainer.mods, caps, &mut drainer.held);
        super::key_dropped::note(counters, posted);
        if posted {
            continue;
        }
        let _ = drainer.held.release(keycode);
    }
    drainer.mods = 0;
}
