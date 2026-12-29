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

//! A heap started small (libc heap/init.rs init_from), as the desktop shell
//! starts one when its usual start is refused: small blocks serve from the
//! start without a map, and the heap grows past it to its cap as before.

use super::growth_tests::{heap, serial, take};
use crate::mem::maps;

const MIB: usize = 1 << 20;
/// The shell's short start and its cap (capsule_desktop_shell heap_size.rs).
const SHORT_START: usize = 2 * MIB;
const SHELL_HEAP: usize = 16 * MIB + 2 * 3840 * 2160 * 4;

#[test]
fn a_short_start_serves_small_blocks_without_a_map() {
    let _s = serial();
    let h = heap(SHORT_START, SHELL_HEAP);
    for _ in 0..16 {
        assert!(!take(h, 64 * 1024).is_null());
    }
    assert!(maps().is_empty(), "{:?}", maps());
}

#[test]
fn a_short_start_grows_to_a_screen_sized_block_under_its_cap() {
    let _s = serial();
    let h = heap(SHORT_START, SHELL_HEAP);
    let frame = 1280 * 800 * 4;
    assert!(!take(h, frame).is_null(), "a back frame of the least display");
    assert!(!maps().is_empty());
    assert!(SHORT_START + maps().iter().sum::<usize>() <= SHELL_HEAP, "{:?}", maps());
}
