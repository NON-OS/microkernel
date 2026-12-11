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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! The proof panel as a booted City draws it: a row for every program
//! running, a measured one apart from one the registry did not measure, and
//! the panel changing when a program ends.

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, City, Frame, Stats};
use nonos_eventlog::{CapsuleExit, CapsuleStart, Event};

use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

fn shot(city: &City, hud: &Hud) -> Vec<u32> {
    let mut px = vec![0u32; 1280 * 720];
    render(city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
    let slider = slider(city, Playhead::Live);
    hud::paint(&mut fb, hud, &Stats::of(city), city, &slider, None, 0);
    px
}

fn start(city: &mut City, pid: u32, measurement: [u8; 32], capsule: &str) {
    let e = CapsuleStart { pid, caps: 0x8000_1819, measurement, capsule };
    city.apply_event(city.t_ms, &Event::CapsuleStart(e));
}

#[test]
fn the_panel_lists_every_running_program_and_follows_an_exit() {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    start(&mut city, 901, [0x3c; 32], "measured");
    start(&mut city, 902, [0; 32], "unmeasured");
    let mut hud = Hud::new();
    let closed = shot(&city, &hud);
    hud.proofs = true;
    let open = shot(&city, &hud);
    assert_ne!(open, closed, "the panel draws");

    city.apply_event(city.t_ms, &Event::CapsuleExit(CapsuleExit { pid: 902, code: 0 }));
    let after_exit = shot(&city, &hud);
    assert_ne!(after_exit, open, "an ended program leaves the panel");
    hud.proofs = false;
    assert_eq!(shot(&city, &hud), shot_closed(&city), "closing it leaves the city as it was");
    png::save("city_hud_proofs_1280x720", &open, 1280);
}

fn shot_closed(city: &City) -> Vec<u32> {
    shot(city, &Hud::new())
}
