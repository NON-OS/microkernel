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

//! A key or a press sent through the wallet's own event path, the frame
//! drawn again after it as the shell would.

use nonos_app_skeleton::{InputEvent, InputKind};
use wallet_screen_proofs::wallet::event::on_event;
use wallet_screen_proofs::wallet::screen::hits::{self, Press};
use wallet_screen_proofs::wallet::state::State;

use crate::side_keys::presses;

pub fn key(state: &mut State, code: u32) {
    let e = InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    on_event(state, e);
    presses(state);
}

/// Press `press` with the pointer at the middle of where it was drawn.
pub fn click(state: &mut State, press: Press) {
    presses(state);
    let at = (0..hits::count()).filter_map(hits::nth).find(|(p, _)| *p == press);
    let (_, r) = at.expect("the press is drawn");
    let mut e = InputEvent {
        kind: InputKind::ButtonDown,
        flags: 0,
        code: 0,
        x: (r.x + r.w / 2) as i32,
        y: (r.y + r.h / 2) as i32,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    on_event(state, e);
    e.kind = InputKind::ButtonUp;
    on_event(state, e);
    presses(state);
}
