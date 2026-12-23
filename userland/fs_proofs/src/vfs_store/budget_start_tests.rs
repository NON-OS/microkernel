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

//! The heap vfs starts on (capsule_vfs main.rs): the floor when memory
//! allows, a smaller first budget when it is short, largest first, and none
//! only when not the heap of even the least budget can be made.

use crate::store::budget_size::{first_heap, DATA_BYTES_MAX, HEAP_BESIDE, START_BUDGETS};

#[test]
fn the_floor_when_memory_allows() {
    assert_eq!(first_heap(|_| true), Some(DATA_BYTES_MAX));
}

#[test]
fn a_shortage_takes_the_largest_budget_whose_heap_fits_asking_largest_first() {
    // The linux lane: three 64 MiB pieces mapped, the fourth refused.
    let room = 3 * (64 << 20);
    let mut asked = Vec::new();
    let got = first_heap(|bytes| {
        asked.push(bytes);
        bytes <= room
    });
    assert_eq!(got, Some(32 << 20));
    let want: Vec<usize> = START_BUDGETS.iter().map(|b| b + HEAP_BESIDE).collect();
    assert_eq!(asked, want, "largest first, each asked once");
    assert!(asked.windows(2).all(|w| w[0] > w[1]));
}

#[test]
fn none_when_not_even_the_least_fits() {
    assert_eq!(first_heap(|bytes| bytes < HEAP_BESIDE + (32 << 20)), None);
}
