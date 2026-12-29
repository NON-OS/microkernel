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

//! The shell refused its usual heap start on the least machine (8 MiB with
//! 7 MiB free): it ended, was started again, was refused at its load, and
//! after eight starts was left off with nothing on the screen. It now asks
//! for a smaller start of the same heap and stays up, so setup can put the
//! plain refusal on the screen (setup/short_rule.rs).

use crate::shell_heap_size::{SHELL_HEAP, SHORT_START};

const MAIN: &str = include_str!("../../../capsule_desktop_shell/src/main.rs");
const INIT: &str = include_str!("../../../libc/src/heap/init.rs");
const FLOOR: usize = 8 << 20;
/// Free when the shell asked for its heap on the least machine.
const FREE_THEN: usize = 7 << 20;

#[test]
fn a_refused_start_asks_for_a_short_one_before_the_shell_ends() {
    let usual = MAIN.find("if heap_init_sized(heap_size::SHELL_HEAP).is_err() {").expect("usual");
    let short = MAIN
        .find("if heap_init_from(heap_size::SHORT_START, heap_size::SHELL_HEAP).is_err() {")
        .expect("the short start asked for");
    let end = MAIN.find("mk_exit(1);").expect("an end");
    assert!(usual < short && short < end, "asked after the usual, before the end");
}

#[test]
fn the_short_start_fits_beside_a_backing_and_the_refusal_where_the_usual_did_not() {
    const { assert!(SHORT_START < FLOOR && SHORT_START >= 1 << 20) };
    let backing = 1280 * 800 * 4;
    let refusal = 720 * 112 * 4;
    assert!(SHORT_START + backing + refusal <= FREE_THEN);
    const { assert!(FLOOR > FREE_THEN, "the usual start was refused there") };
    const { assert!(SHORT_START < SHELL_HEAP) };
}

#[test]
fn the_short_start_maps_only_its_first_piece_of_the_same_cap() {
    assert!(INIT.contains("init_from(bytes.min(super::growth::FLOOR), bytes)"));
    assert!(INIT.contains("let floor = first.min(bytes);"));
    assert!(INIT.contains("super::growth::bound(floor, bytes);"), "grows to the cap");
}
