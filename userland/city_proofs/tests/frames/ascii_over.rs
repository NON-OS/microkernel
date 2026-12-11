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
//! The names and agents over the ASCII look (city_neon ascii_over.rs): an
//! agent is its own `@` in its colour; a name is set in letters on a dark
//! band one cell below where it goes, centred, moved in from the edge, and
//! not set when it falls outside the picture.

use city_neon::ascii::{Type, CELL};
use city_neon::ascii_letters::{index, rows};
use city_neon::ascii_over::{over, BAND, NAME_INK};
use city_neon::marks::{Agent, Mark};

const COLS: usize = 20;
const ROWS: usize = 6;

fn grid() -> Vec<Type> {
    vec![Type { face: 0, ink: 0x0011_2233, ground: 0x0001_0203 }; COLS * ROWS]
}

fn px(cell: (usize, usize)) -> (i64, i64) {
    ((cell.0 * CELL.0 + 1) as i64, (cell.1 * CELL.1 + 2) as i64)
}

fn word(g: &[Type], row: usize) -> String {
    g[row * COLS..(row + 1) * COLS]
        .iter()
        .map(|t| if t.ground == BAND { (b'A'..=b'Z').find(|&c| index(c) == t.face).map_or(' ', char::from) } else { '.' })
        .collect()
}

#[test]
fn an_agent_is_its_own_at_sign_in_its_colour() {
    let mut g = grid();
    over(&mut g, COLS, &[], &[Agent { at: px((4, 2)), ink: 0xFFFF_30C0 }]);
    let t = g[2 * COLS + 4];
    assert_eq!(rows(t.face), rows(9), "the ramp's densest character, @");
    assert_eq!(t.ink, 0x00FF_30C0);
    assert_eq!(t.ground, 0x0001_0203, "its ground kept");
}

#[test]
fn a_name_sits_one_cell_below_centred_and_moved_in_from_the_edge() {
    let mut g = grid();
    let names = [
        Mark { at: px((10, 1)), text: "HALL".into() },
        Mark { at: px((19, 3)), text: "PLANT".into() },
        Mark { at: (-50, 2), text: "GONE".into() },
        Mark { at: px((3, ROWS - 1)), text: "LOW".into() },
    ];
    over(&mut g, COLS, &names, &[]);
    assert_eq!(word(&g, 2), "....... HALL .......", "centred under x 10");
    assert_eq!(&word(&g, 4)[COLS - 7..], " PLANT ", "pulled in from the east edge");
    assert!(g.iter().all(|t| t.face != index(b'G') || t.ground != BAND), "a name off the picture is not set");
    assert!(!word(&g, ROWS - 1).contains("LOW"), "nor one whose band would fall below it");
    assert!(g.iter().filter(|t| t.ground == BAND).all(|t| t.ink == NAME_INK));
}
