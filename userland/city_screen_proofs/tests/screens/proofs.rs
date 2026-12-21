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

//! The proof panel of the City open over the recorded City, with a measured
//! program and one the registry did not measure, and again once the
//! unmeasured one has ended.

use city_screen_proofs::{replay, TERMINAL16};
use nonos_city::City;
use nonos_eventlog::{CapsuleExit, CapsuleStart, Event};

use crate::city::hud::Hud;
use crate::frames::Drawn;

fn start(city: &mut City, pid: u32, measurement: [u8; 32], capsule: &str) {
    let e = CapsuleStart { pid, caps: 0x8000_1819, measurement, capsule };
    city.apply_event(city.t_ms, &Event::CapsuleStart(e));
}

/// The recorded City with a measured and an unmeasured program started.
fn running() -> City {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    start(&mut city, 901, [0x3c; 32], "measured");
    start(&mut city, 902, [0; 32], "unmeasured");
    city
}

/// The same City once the unmeasured program has ended.
fn ended() -> City {
    let mut city = running();
    city.apply_event(city.t_ms, &Event::CapsuleExit(CapsuleExit { pid: 902, code: 0 }));
    city
}

fn open(hud: &mut Hud) {
    hud.proofs = true;
}

pub const STATES: [Drawn; 2] =
    [("city_01_proofs_running", running, open), ("city_02_proofs_ended", ended, open)];
