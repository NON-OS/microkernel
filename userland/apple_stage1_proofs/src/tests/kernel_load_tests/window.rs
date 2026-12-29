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

//! The execute window: a kernel goes inside it or nowhere, and without one
//! goes in RAM from the top of what iBoot placed.

use super::*;
use crate::kernel_load::{place_in, NoRoom};

const END: u64 = TEXT + 0x6100;

#[test]
fn a_kernel_goes_inside_the_window_and_not_at_the_top() {
    let window = Some((TOP + 4 * BLOCK, TOP + 4 * BLOCK + END));
    let p = place_in(&layout(), window, TOP, RAM, RAM_END, &[]).unwrap();
    assert_eq!((p.block, p.end), (TOP + 4 * BLOCK, TOP + 4 * BLOCK + END));
}

#[test]
fn a_kernel_one_byte_past_the_window_is_refused_with_ram_to_spare() {
    let window = Some((TOP + 4 * BLOCK, TOP + 4 * BLOCK + END - 1));
    let got = place_in(&layout(), window, TOP, RAM, RAM_END, &[]);
    assert_eq!(got, Err(NoRoom::Window));
}

#[test]
fn a_window_the_stage_fills_is_refused() {
    let (lo, hi) = (TOP, TOP + 2 * BLOCK);
    let got = place_in(&layout(), Some((lo, hi)), TOP, RAM, RAM_END, &[(lo, BLOCK + 1)]);
    assert_eq!(got, Err(NoRoom::Window));
}

#[test]
fn a_window_past_the_end_of_ram_holds_only_what_ram_does() {
    let got = place_in(&layout(), Some((TOP, RAM_END)), TOP, RAM, TOP + END - 1, &[]);
    assert_eq!(got, Err(NoRoom::Window));
}

#[test]
fn with_no_window_a_kernel_goes_where_ram_has_room() {
    let l = layout();
    let p = place_in(&l, None, TOP, RAM, RAM_END, &[(TOP, 1)]).unwrap();
    assert_eq!(Some(p), place(&l, TOP, RAM, RAM_END, &[(TOP, 1)]));
    assert_eq!(place_in(&l, None, TOP, RAM, TOP + END - 1, &[]), Err(NoRoom::Ram));
}
