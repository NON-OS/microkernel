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

//! The shinobi's footwork: setting off and stopping each kick up dust that
//! is gone within half a second, and a figure that stands raises none.

use nonos_scene::{Cell, Inputs, Renderer};

fn frame(r: &mut Renderer, dt: f32) -> Vec<Cell> {
    r.frame(&Inputs::default(), dt).to_vec()
}

fn differs(a: &[Cell], b: &[Cell]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

/// A renderer whose figure ran east for a second and has just stopped,
/// with the dust of its stop in the air.
fn just_stopped() -> Renderer {
    let mut r = Renderer::new(243, 66);
    for _ in 0..20 {
        r.walk(1.0, 0.0, 0.05);
        frame(&mut r, 0.05);
    }
    // Long enough for the dust of setting off to have settled.
    assert!(r.walk(0.0, 0.0, 0.05), "stopping changes the frame");
    r
}

#[test]
fn stopping_kicks_up_dust_that_settles() {
    let mut r = just_stopped();
    let dusty = frame(&mut r, 0.0);
    for _ in 0..6 {
        frame(&mut r, 0.1);
    }
    // 0.6 s on, between two frames of the idle breath at the same phase.
    let settled = frame(&mut r, 0.0);
    let mut s = just_stopped();
    for _ in 0..6 {
        frame(&mut s, 0.1);
    }
    assert!(differs(&dusty, &settled) > 0, "the stop's dust shows");
    assert_eq!(differs(&settled, &frame(&mut s, 0.0)), 0, "and is gone");
}

#[test]
fn a_figure_that_stands_raises_no_dust() {
    let mut r = Renderer::new(243, 66);
    frame(&mut r, 0.1);
    let a = frame(&mut r, 0.0);
    assert!(!r.walk(0.0, 0.0, 0.05));
    assert_eq!(differs(&a, &frame(&mut r, 0.0)), 0);
}
