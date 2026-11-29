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

//! The street: the figure runs east and west at its speed, stops at the
//! city's ends, and each place is in reach only when it stands there.

use nonos_scene::{Renderer, Spot};

fn run(r: &mut Renderer, dx: f32, secs: f32) {
    let mut t = 0.0;
    while t < secs {
        r.walk(dx, 0.0, 0.05);
        t += 0.05;
    }
    r.walk(0.0, 0.0, 0.05);
}

#[test]
fn the_figure_runs_along_the_street_and_not_up_it() {
    let mut r = Renderer::new(243, 66);
    let (x0, _) = r.figure_at();
    run(&mut r, 1.0, 1.0);
    let (x1, z) = r.figure_at();
    assert!((x1 - x0 - 64.0).abs() < 4.0, "a second east is 64 pixels: {x0} to {x1}");
    assert_eq!(z, 0.0);
    assert!(!r.walk(0.0, 1.0, 0.5), "up does not move a figure on a street");
}

#[test]
fn the_figure_stops_at_the_city_ends() {
    let mut r = Renderer::new(243, 66);
    run(&mut r, -1.0, 30.0);
    assert!(r.figure_at().0 >= 0.0);
    run(&mut r, 1.0, 60.0);
    assert!(r.figure_at().0 <= 1040.0);
}

#[test]
fn each_place_is_in_reach_only_at_it() {
    let mut r = Renderer::new(243, 66);
    run(&mut r, -1.0, 0.75);
    assert_eq!(r.spot(), Some(Spot::Console), "the console is just west of the start");
    let mut seen = vec![];
    for _ in 0..400 {
        r.walk(1.0, 0.0, 0.05);
        if let Some(s) = r.spot() {
            if seen.last() != Some(&s) {
                seen.push(s);
            }
        }
    }
    assert_eq!(seen, [Spot::Console, Spot::Sign, Spot::Door, Spot::Book, Spot::Stall, Spot::Board]);
}
