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

//! The Power card's battery and airplane rows on serial each time the
//! General page opens, `[SETTINGS] Power: battery No battery` for one, so a
//! boot check reads what the card tells the person; the battery row again
//! each time it changes while the page is open.

use super::power::{battery_said, Battery, AIRPLANE};
use nonos_app_skeleton::log_line::{say as log, Line};

pub fn say(b: Battery) {
    say_battery(b);
    let line = Line::new(b"SETTINGS").text(b"Power: airplane mode ");
    let _ = log(&line.text(AIRPLANE.as_bytes()));
}

pub fn say_battery(b: Battery) {
    let (charge, words, _) = battery_said(b);
    let line = Line::new(b"SETTINGS").text(b"Power: battery ");
    let line = match charge {
        Some(p) => line.num(i64::from(p)),
        None => line,
    };
    let _ = log(&line.text(words.as_bytes()));
}
