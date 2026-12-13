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
//! legend, R the recordings, Esc closes; Up and Down pick in every mode and
//! H halts only in Command; the keys work of the time slider everywhere; the
//! picked agent stays among the agents there are.

use nonos_app_skeleton::{KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_RIGHT, KEY_UP};

use super::city::hud::Hud;
use super::city::mode::{on_key, Action, Mode, SEEK_MS};

#[test]
fn letters_switch_modes_in_either_case() {
    let letters =
        [('w', Mode::Work), ('Q', Mode::Watch), ('C', Mode::Command), ('s', Mode::Spectate)];
    for (c, mode) in letters {
        assert_eq!(on_key(Mode::Watch, c as u32), Action::Switch(mode));
    }
    assert_eq!(on_key(Mode::Spectate, 'L' as u32), Action::Legend);
    assert_eq!(on_key(Mode::Command, KEY_ESC), Action::Close);
    assert_eq!(on_key(Mode::Watch, 'u' as u32), Action::Nothing);
    assert_eq!(Hud::new().mode, Mode::Work, "the city opens on the agents at work");
}

#[test]
fn picking_is_everywhere_and_halting_belongs_to_command() {
    for mode in [Mode::Watch, Mode::Command, Mode::Spectate] {
        assert_eq!(on_key(mode, KEY_UP), Action::Pick(-1));
        assert_eq!(on_key(mode, KEY_DOWN), Action::Pick(1));
        assert_eq!(on_key(mode, KEY_ENTER), Action::Open);
        assert_eq!(on_key(mode, 'r' as u32), Action::Recordings);
    }
    assert_eq!(on_key(Mode::Command, 'h' as u32), Action::Toggle);
    assert_eq!(on_key(Mode::Command, 'y' as u32), Action::Approve(true));
    assert_eq!(on_key(Mode::Command, 'n' as u32), Action::Approve(false));
    for key in ['h', 'y', 'n'] {
        assert_eq!(on_key(Mode::Watch, key as u32), Action::Nothing);
    }
}

#[test]
fn the_time_sliders_keys_work_in_every_mode() {
    for mode in [Mode::Watch, Mode::Command, Mode::Spectate] {
        assert_eq!(on_key(mode, KEY_LEFT), Action::Seek(-SEEK_MS));
        assert_eq!(on_key(mode, KEY_RIGHT), Action::Seek(SEEK_MS));
        assert_eq!(on_key(mode, KEY_END), Action::Live);
        assert_eq!(on_key(mode, ' ' as u32), Action::PlayPause);
        assert_eq!(on_key(mode, ']' as u32), Action::Speed(true));
        assert_eq!(on_key(mode, '[' as u32), Action::Speed(false));
        assert_eq!(on_key(mode, 'f' as u32), Action::Fork);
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

#[test]
fn the_agora_and_receipt_keys_are_letters_in_every_mode() {
    for mode in [Mode::Watch, Mode::Command, Mode::Spectate] {
        for (c, action) in [
            ('a', Action::Agora),
            ('g', Action::Greet),
            ('v', Action::Visit),
            ('m', Action::Compose),
            ('p', Action::Paste),
            ('O', Action::Gate),
            ('k', Action::Receipt),
            ('i', Action::Proofs),
        ] {
            assert_eq!(on_key(mode, c as u32), action, "{c}");
        }
    }
}
