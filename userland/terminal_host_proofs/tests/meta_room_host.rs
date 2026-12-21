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
//! The ink of the duration beside a command block.
// The meta beside a command keeps off the command's text: pieces are kept
// from the edge in while they clear it, and the first that would not ends
// the run. Widths here are the meta's at the usual size and at 200%.

#[path = "../../capsule_terminal/src/paint/meta_room.rs"]
mod meta_room;

use meta_room::pieces_clear;

const GAP: i32 = 8;

#[test]
fn a_short_command_keeps_every_piece() {
    assert_eq!(pieces_clear(&[9, 52, 30], 900, GAP, 200), 3);
    assert_eq!(pieces_clear(&[18, 104, 60], 900, GAP, 200), 3);
}

#[test]
fn a_long_command_gives_up_the_duration_then_the_time_then_the_mark() {
    let w = [18, 104, 60];
    let ends = [900 - 18, 900 - 18 - GAP - 104, 900 - 18 - GAP - 104 - GAP - 60];
    assert_eq!(pieces_clear(&w, 900, GAP, ends[2]), 3);
    assert_eq!(pieces_clear(&w, 900, GAP, ends[2] + 1), 2);
    assert_eq!(pieces_clear(&w, 900, GAP, ends[1] + 1), 1);
    assert_eq!(pieces_clear(&w, 900, GAP, ends[0] + 1), 0);
}

#[test]
fn a_running_command_has_no_mark_and_no_gap_for_one() {
    assert_eq!(pieces_clear(&[0, 52, 30], 900, GAP, 900 - 52 - GAP - 30), 3);
    assert_eq!(pieces_clear(&[0, 52, 30], 900, GAP, 900 - 52 - GAP - 29), 2);
}

#[test]
fn nothing_is_left_of_the_floor_whatever_was_kept() {
    let w = [18, 104, 60];
    for floor in 0..=900 {
        let n = pieces_clear(&w, 900, GAP, floor);
        let left = 900 - w[..n].iter().sum::<i32>() - GAP * n.saturating_sub(1) as i32;
        assert!(left >= floor, "floor {floor}: {n} pieces reach {left}");
    }
}
