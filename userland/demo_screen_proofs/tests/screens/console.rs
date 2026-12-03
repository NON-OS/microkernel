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

//! The terminal opens on its world; a proof of the shell steps into the
//! console first, through the door as Ctrl+` opens it, and waits it out.

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, MOD_CTRL};

/// The door's 280 ms, and a frame over.
const DOOR_WAIT_MS: i64 = 300;

pub fn step_in(t: &mut Terminal) {
    let flags = MOD_CTRL;
    let code = '`' as u32;
    let step = InputEvent {
        kind: InputKind::KeyDown,
        flags,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    t.on_event(step);
    nonos_libc::pass_ms(DOOR_WAIT_MS);
    t.on_tick();
    _ = t.take_damage();
}
