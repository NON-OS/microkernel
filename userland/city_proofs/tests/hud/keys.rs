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
//! The keys: W, C and S move between the modes in either case, L opens the
//! legend, Esc closes; Up, Down and H act only in Command; the picked agent
//! stays among the agents there are.

use nonos_app_skeleton::{KEY_DOWN, KEY_ESC, KEY_UP};

use super::city::hud::Hud;
use super::city::mode::{on_key, Action, Mode};

#[test]
fn letters_switch_modes_in_either_case() {
    for (c, mode) in [('w', Mode::Watch), ('C', Mode::Command), ('s', Mode::Spectate)] {
        assert_eq!(on_key(Mode::Watch, c as u32), Action::Switch(mode));
    }
    assert_eq!(on_key(Mode::Spectate, 'L' as u32), Action::Legend);
    assert_eq!(on_key(Mode::Command, KEY_ESC), Action::Close);
    assert_eq!(on_key(Mode::Watch, 'q' as u32), Action::Nothing);
}

#[test]
fn picking_and_halting_belong_to_command() {
    assert_eq!(on_key(Mode::Command, KEY_UP), Action::Pick(-1));
    assert_eq!(on_key(Mode::Command, KEY_DOWN), Action::Pick(1));
    assert_eq!(on_key(Mode::Command, 'h' as u32), Action::Toggle);
    for key in [KEY_UP, KEY_DOWN, 'h' as u32] {
        assert_eq!(on_key(Mode::Watch, key), Action::Nothing);
    }
}

#[test]
fn the_pick_stays_among_the_agents() {
    let mut hud = Hud::new();
    hud.pick(-1, 5);
    assert_eq!(hud.picked, 0);
    hud.pick(9, 5);
    assert_eq!(hud.picked, 4);
    hud.pick(1, 0);
    assert_eq!(hud.picked, 0);
}
