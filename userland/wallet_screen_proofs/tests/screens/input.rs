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
    sent(state, code);
    presses(state);
}

/// A key to the frame last drawn, none drawn after it.
pub fn sent(state: &mut State, code: u32) {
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

/// A chord with Ctrl or Alt types nothing into the recovery words. Drawn
/// frames share the scale, so this runs in the order sides.rs keeps.
pub fn a_letter_with_ctrl_or_alt_held_types_nothing_into_the_words() {
    use wallet_screen_proofs::wallet::state::VIEW_RECOVER;
    let mut s = crate::side_states::opened(VIEW_RECOVER);
    presses(&s);
    key(&mut s, u32::from(b'a'));
    assert_eq!(s.custody.recover_len, 1, "a plain letter is typed");
    use nonos_app_skeleton::{MOD_ALT, MOD_CTRL};
    for (code, flags) in [(b'v', MOD_CTRL), (b'V', MOD_CTRL), (b'c', MOD_CTRL), (b'b', MOD_ALT)] {
        let e = InputEvent {
            kind: InputKind::KeyDown,
            flags,
            code: u32::from(code),
            x: 0,
            y: 0,
            delta_x: 0,
            delta_y: 0,
            timestamp_ns: 0,
        };
        on_event(&mut s, e);
        presses(&s);
    }
    assert_eq!(s.custody.recover_len, 1, "a chord types nothing");
}
