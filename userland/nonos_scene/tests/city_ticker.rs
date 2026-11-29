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

//! The jobs board's ticker: the running job's command runs across the
//! board's screen while jobs run, moves, keeps to the screen, and is not
//! drawn with no job running however it was set.

use nonos_scene::{Cell, Inputs, Renderer};

/// The frame `secs` in, by the board (eleven seconds' run east), with
/// `jobs` running and the ticker told `text`.
fn at_board(jobs: u8, text: &[u8], secs: f32) -> Vec<Cell> {
    let mut r = Renderer::new(243, 66);
    for _ in 0..(11.3 / 0.05) as usize {
        r.walk(1.0, 0.0, 0.05);
    }
    r.walk(0.0, 0.0, 0.05);
    r.board_text(text);
    let inp = Inputs { jobs, ..Inputs::default() };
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
fn the_running_job_runs_across_the_board() {
    let plain = at_board(1, b"", 2.0);
    let named = at_board(1, b"linux sleep 600", 2.0);
    let n = differs(&plain, &named);
    // The band is the screen wide (64 pixels) and seven tall: four cells.
    assert!(n > 20, "the words show: {n} cells");
    assert!(n <= 65 * 4, "and keep to the screen's band: {n} cells");
}

#[test]
fn the_ticker_moves() {
    let a = at_board(1, b"linux sleep 600", 2.0);
    let b = at_board(1, b"linux sleep 600", 2.2);
    let words = |c: &[Cell]| c.to_vec();
    assert!(differs(&words(&a), &words(&b)) > 0);
}

#[test]
fn no_job_running_no_words() {
    assert_eq!(differs(&at_board(0, b"", 2.0), &at_board(0, b"linux sleep 600", 2.0)), 0);
}

#[test]
fn a_long_command_is_cut_not_refused() {
    let long = [b'x'; 400];
    assert_eq!(at_board(1, &long, 1.0).len(), 243 * 66);
}
