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

//! One frame with its colours, a cell a word: its glyph and colour, then
//! its upper and lower pixels (`CCRRGGBB` `TTTTTT` `BBBBBB` in hex),
//! a row a line: for drawing the frame to an image off the machine.
//! `cells_dump COLS ROWS [WALK_X WALK_Y SECS]` walks the figure first.

fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let at = |i: usize, d: f32| *a.get(i).unwrap_or(&d);
    let (c, r) = (at(0, 243.0) as usize, at(1, 66.0) as usize);
    let mut rd = nonos_scene::Renderer::new(c, r);
    let inp = nonos_scene::Inputs {
        windows: [1.0, 1.0, 0.0, 1.0, 0.0, 1.0],
        lamps: [1.0, 0.0],
        release: 0,
        cpu: 0.6,
        jobs: 1,
        apps: 2,
        net: 2,
    };
    let walk = at(4, 0.0);
    let mut t = 0.0;
    while t < walk {
        rd.walk(at(2, 0.0), at(3, 0.0), 0.05);
        t += 0.05;
    }
    let mut cells = Vec::new();
    for _ in 0..40 {
        cells = rd.frame(&inp, 0.1).to_vec();
    }
    for row in cells.chunks(c) {
        let words: Vec<String> = row
            .iter()
            .map(|x| {
                let [t, b] = x.px;
                format!(
                    "{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
                    x.ch, x.rgb[0], x.rgb[1], x.rgb[2], t[0], t[1], t[2], b[0], b[1], b[2]
                )
            })
            .collect();
        println!("{}", words.join(" "));
    }
}
