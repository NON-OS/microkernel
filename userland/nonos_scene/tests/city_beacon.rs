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

//! The antenna's beacon: a colour of its own for each state of the
//! anonymity network, steady when linked, blinking while it waits for a
//! gateway, and nothing else in the street moved by it.

use nonos_scene::{Cell, Inputs, Renderer};

/// The frame `secs` in at the start of the street, by the console.
fn at(net: u8, secs: f32) -> Vec<Cell> {
    let mut r = Renderer::new(243, 66);
    let inp = Inputs { net, ..Inputs::default() };
    let mut out = Vec::new();
    for _ in 0..(secs / 0.05) as usize {
        out = r.frame(&inp, 0.05).to_vec();
    }
    out
}

fn differs(a: &[Cell], b: &[Cell]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

#[test]
fn each_state_has_its_own_colour_in_a_few_cells() {
    let (down, linked) = (at(0, 0.3), at(2, 0.3));
    let n = differs(&down, &linked);
    assert!(n > 0 && n <= 8, "only the beacon changes: {n} cells");
}

#[test]
fn waiting_for_a_gateway_blinks_and_linked_holds() {
    // At 0.8 blinks a second the lamp is lit for the first 0.625 s.
    assert!(differs(&at(1, 0.3), &at(1, 0.9)) > 0, "waiting blinks");
    let (a, b) = (at(2, 0.3), at(2, 0.9));
    let (base_a, base_b) = (at(0, 0.3), at(0, 0.9));
    assert_eq!(differs(&a, &b), differs(&base_a, &base_b), "linked holds steady");
}
