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

//! The street's words: the hint over a place is drawn while the figure is
//! in reach of it, wherever on the window it falls, and gone once the
//! figure walks out of reach.

use nonos_scene::{Cell, Inputs, Renderer, Spot};

/// The window's top rows, above anything but the words that stand there.
const TOP: usize = 24;

fn top(r: &mut Renderer) -> Vec<Cell> {
    let cols = r.cols;
    r.frame(&Inputs::default(), 0.0)[..TOP * cols].to_vec()
}

#[test]
fn a_place_in_reach_says_what_it_is_for() {
    // Wider than the city, so the camera holds still and only the figure
    // and the words move: the hint sits well right of the window's edge.
    let mut r = Renderer::new(1400, 66);
    r.frame(&Inputs::default(), 0.1);
    while r.spot() != Some(Spot::Sign) {
        r.walk(1.0, 0.0, 0.05);
    }
    r.walk(0.0, 0.0, 0.05);
    let near = top(&mut r);
    while r.spot().is_some() || r.figure_at().0 < 230.0 {
        r.walk(1.0, 0.0, 0.05);
    }
    r.walk(0.0, 0.0, 0.05);
    let away = top(&mut r);
    let differs = near.iter().zip(&away).filter(|(a, b)| a != b).count();
    assert!(differs > 10, "the hint over the sign is drawn: {differs} cells");
}
