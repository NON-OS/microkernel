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

//! The recorded City in the views over the street: Watch with its legend,
//! Command with the first agent picked, and Spectate.

use city_screen_proofs::{replay, TERMINAL16};
use nonos_city::City;

use crate::city::hud::Hud;
use crate::city::mode::Mode;
use crate::frames::Drawn;

fn recorded() -> City {
    replay(TERMINAL16).expect("the recorded log reads")
}

fn watch(hud: &mut Hud) {
    (hud.mode, hud.legend) = (Mode::Watch, true);
}

fn command(hud: &mut Hud) {
    hud.mode = Mode::Command;
}

fn spectate(hud: &mut Hud) {
    hud.mode = Mode::Spectate;
}

pub const STATES: [Drawn; 3] = [
    ("city_03_watch_legend", recorded, watch),
    ("city_04_command", recorded, command),
    ("city_05_spectate", recorded, spectate),
];
