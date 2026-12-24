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

//! The battery on the lock screen: the line the bar's battery tooltip and a
//! screen reader give (battery_text::battery_spoken), so a laptop left
//! locked says it is running low before it runs out. Nothing on a machine
//! with no battery. It sits a line and a half under the note, inside the
//! band a clock tick repaints (server/lock/band.rs), so it stays current
//! while the screen is locked.

use crate::render::ui_font::line_h;
use crate::state::indicators::battery;
use crate::state::indicators::battery_text::{battery_low, battery_spoken, Battery, SPOKEN_MAX};
use nonos_toolkit::theme::roles;

/// The battery line's words and colour, or none on a machine with no battery.
pub fn words(buf: &mut [u8; SPOKEN_MAX]) -> Option<(&str, u32)> {
    let (b, ac, t) = battery::reading();
    if b == Battery::None {
        return None;
    }
    let n = battery_spoken(b, ac, t, buf);
    let k = roles();
    let colour = if battery_low(b, ac) { k.warn.argb() } else { k.muted.argb() };
    Some((core::str::from_utf8(&buf[..n]).unwrap_or(""), colour))
}

/// The top of the battery line under a note whose top is `note_y`, its text
/// `px` points: one line and a half below, so the two never touch.
pub fn top(note_y: u32, px: f32) -> u32 {
    note_y + line_h(px) * 3 / 2
}
