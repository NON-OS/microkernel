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

//! What the machine does shows: a busy machine's windows, its network's
//! lamps, its load's steam and its messages' motes each change the
//! picture.

use nonos_scene::{Cell, Inputs, Renderer};

/// The frame after `secs` of `inp`, the figure first run `east` seconds.
fn settled(inp: Inputs, secs: f32, east: f32) -> Vec<Cell> {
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
fn each_counter_changes_the_picture() {
    let rest = Inputs::default();
    let still = settled(rest, 3.0, 0.0);
    let lit = settled(Inputs { windows: [1.0; 6], ..rest }, 3.0, 0.0);
    assert!(differs(&still, &lit) > 20, "lit windows show");
    // The first street light, lit by traffic in, is two and a half
    // seconds' run east of the start.
    let dark = settled(rest, 3.0, 2.5);
    let lamps = settled(Inputs { lamps: [1.0, 0.0], ..rest }, 3.0, 2.5);
    assert!(differs(&dark, &lamps) > 20, "a lamp lit by traffic in shows");
    let busy = settled(Inputs { cpu: 1.0, ..rest }, 3.0, 0.0);
    assert!(differs(&still, &busy) > 5, "a busy machine's vent steams");
}

#[test]
fn messages_send_motes_between_lit_windows() {
    let mut r = Renderer::new(243, 66);
    let on = Inputs { windows: [1.0; 6], ..Inputs::default() };
    for _ in 0..30 {
        r.frame(&on, 0.1);
    }
    let before = r.frame(&on, 0.0).to_vec();
    let after = r.frame(&Inputs { release: 4, ..on }, 0.2).to_vec();
    assert!(differs(&before, &after) > 0, "motes fly");
}
