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

//! The heap vfs starts on (capsule_vfs main.rs): the whole share of the
//! machine as its cap when the floor of that heap can be made, which maps
//! no more than the floor; a smaller budget only when it cannot, largest
//! first; and none only when not even the least can be made.

use crate::store::budget_size::{first_heap, for_ram, start_budgets, DATA_BYTES_MAX, HEAP_BESIDE};

const MAIN: &str = include_str!("../../../capsule_vfs/src/main.rs");
const RUNNER: &str = include_str!("../../../capsule_vfs/src/server/runner.rs");

#[test]
fn the_share_of_the_machine_when_its_heap_is_made() {
    let wanted = for_ram(6 << 30);
    assert_eq!(first_heap(wanted, |_| true), Some(wanted));
    assert_eq!(first_heap(0, |_| true), Some(DATA_BYTES_MAX), "never below the floor");
}

#[test]
fn a_shortage_takes_the_largest_budget_whose_heap_fits_asking_largest_first() {
    let wanted = for_ram(8 << 30);
    let room = 3 * (64 << 20);
    let mut asked = Vec::new();
    let got = first_heap(wanted, |bytes| {
        asked.push(bytes);
        bytes <= room
    });
    assert_eq!(got, Some(32 << 20));
    let want: Vec<usize> = start_budgets(wanted).iter().map(|b| b + HEAP_BESIDE).collect();
    assert_eq!(asked, want, "largest first, each asked once");
    assert!(asked.windows(2).all(|w| w[0] > w[1]));
}

#[test]
fn none_when_not_even_the_least_fits() {
    assert_eq!(first_heap(DATA_BYTES_MAX, |bytes| bytes < HEAP_BESIDE + (32 << 20)), None);
}

/// The budget is in force from the start, and nothing maps the heap ahead
/// of use: no growth step is left in the receive loop.
#[test]
fn the_budget_is_set_once_and_no_piece_is_mapped_ahead() {
    let first = MAIN.find("first_heap(wanted, |bytes| heap_init_sized(bytes).is_ok())");
    let set = MAIN.find("    set(budget);\n    if budget < DATA_BYTES_MAX {");
    assert!(matches!((first, set), (Some(f), Some(s)) if f < s));
    for gone in ["heap_grow", "Grow::new", "grow.on_idle()"] {
        assert!(!RUNNER.contains(gone) && !MAIN.contains(gone), "{gone}");
    }
}

/// Each growth of the heap is bounded to the machine (budget_size.rs
/// step_for_ram) once the heap is made, before vfs serves a request.
#[test]
fn the_growth_step_is_sized_to_the_machine_before_serving() {
    let step = MAIN.find("nonos_libc::heap_step_max(total.map_or(64 << 20, step_for_ram));");
    let serve = MAIN.find("    server::run();");
    let made = MAIN.find("first_heap(wanted, |bytes| heap_init_sized(bytes).is_ok())");
    assert!(matches!((made, step, serve), (Some(m), Some(s), Some(r)) if m < s && s < r));
}
