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

//! The street's signs of work: jobs running in the console work the board,
//! and apps open on the machine light the hotel's sign, each from its own
//! input and from nothing else.

use nonos_scene::{Cell, Inputs, Renderer};

/// The frame after `secs` of `inp`, the figure first run `east` seconds.
fn after(inp: Inputs, secs: f32, east: f32) -> Vec<Cell> {
    let mut r = Renderer::new(243, 66);
    for _ in 0..(east / 0.05) as usize {
        r.walk(1.0, 0.0, 0.05);
    }
    r.walk(0.0, 0.0, 0.05);
    let mut out = Vec::new();
    for _ in 0..(secs / 0.1) as usize {
        out = r.frame(&inp, 0.1).to_vec();
    }
    out
}

fn differs(a: &[Cell], b: &[Cell]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

#[test]
fn running_jobs_work_the_board() {
    // The board is eleven seconds' run east of the start.
    let idle = after(Inputs::default(), 2.0, 11.3);
    let busy = after(Inputs { jobs: 2, ..Inputs::default() }, 2.0, 11.3);
    assert!(differs(&idle, &busy) > 20, "a board with jobs running is lit");
}

#[test]
fn open_apps_light_the_hotel_sign_more_the_more_are_open() {
    // The hotel is four seconds' run east of the start.
    let none = after(Inputs::default(), 1.0, 3.9);
    let one = after(Inputs { apps: 1, ..Inputs::default() }, 1.0, 3.9);
    let three = after(Inputs { apps: 3, ..Inputs::default() }, 1.0, 3.9);
    assert!(differs(&none, &one) > 20, "a room let lights the sign");
    assert!(differs(&one, &three) > 20, "more rooms, a brighter sign");
}

#[test]
fn jobs_and_apps_leave_the_rest_of_the_street_alone() {
    // At the start neither the board nor the hotel is on screen.
    let rest = after(Inputs::default(), 1.0, 0.0);
    let both = after(Inputs { jobs: 4, apps: 4, ..Inputs::default() }, 1.0, 0.0);
    assert_eq!(differs(&rest, &both), 0);
}
