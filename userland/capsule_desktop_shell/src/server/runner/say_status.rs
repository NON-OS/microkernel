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

//! The bar's network and battery icons, said in the words a tooltip or a
//! screen reader gives them (state/indicators/battery_text/spoken.rs), on the
//! held log each time what they show changes: once, not every second.

use nonos_libc::slice::debug_held::debug_line_if_held;

use crate::state::indicators::battery;
use crate::state::indicators::battery_text::{battery_spoken, net_spoken, SPOKEN_MAX};
use crate::state::Context;

const TAG: &[u8] = b"[BAR] ";

pub(super) fn say_status(ctx: &mut Context) {
    let (b, ac, t) = battery::reading();
    let now = ((ctx.readings.net_was_online, ctx.readings.net_no_internet), b, ac, t);
    if ctx.readings.status_said == Some(now) {
        return;
    }
    ctx.readings.status_said = Some(now);
    let mut words = [0u8; SPOKEN_MAX];
    let wn = battery_spoken(b, ac, t, &mut words);
    let net = net_spoken(now.0 .0, now.0 .1);
    let mut line = [0u8; TAG.len() + 2 * SPOKEN_MAX + 3];
    let mut n = 0;
    for part in [TAG, net, b". ", &words[..wn], b"\n"] {
        line[n..n + part.len()].copy_from_slice(part);
        n += part.len();
    }
    debug_line_if_held(&line[..n]);
}
