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
//! The last check of the loader before the handoff (src/entry/room.rs and
//! src/loader/room): what is free once the kernel and its copies are in
//! place, set against what the system takes, and the least memory the
//! person is told when it is too little. The real need.rs, by path.

use crate::room_need::{heap_mib, least_mib, need_mib, HEAP_MAX_MIB, HEAP_MIN_MIB, SYSTEM_MIB};

#[test]
fn the_heap_is_the_one_the_kernel_carves() {
    let constants = include_str!("../../../src/memory/heap/constants.rs");
    let min = format!("SECOND_REGION_MIN: usize = {HEAP_MIN_MIB} * 1024 * 1024;");
    let max = format!("SECOND_REGION_MAX: usize = {HEAP_MAX_MIB} * 1024 * 1024;");
    assert!(constants.contains(&min) && constants.contains(&max));
    let sizing = include_str!("../../../src/memory/heap/manager/sizing.rs");
    assert!(sizing.contains("let eighth = (ram / 8).min(max as u64) as usize;"));
    assert_eq!((heap_mib(100), heap_mib(1600), heap_mib(8192)), (32, 200, 256));
    assert_eq!((heap_mib(255), heap_mib(256), heap_mib(2048), heap_mib(2056)), (32, 32, 256, 256));
}

#[test]
fn free_memory_that_holds_the_system_and_its_heap_starts_it() {
    assert_eq!(need_mib(2048), SYSTEM_MIB + 256);
    assert_eq!(SYSTEM_MIB, 774, "the 8 GiB boot of the test image took this after the handoff");
    assert_eq!(least_mib(2048, need_mib(2048)), None);
    assert_eq!(least_mib(1984, 1042), None, "the rows of --mem least, after the copies");
    assert!(least_mib(2048, need_mib(2048) - 1).is_some(), "a MiB short");
}

#[test]
fn the_machine_acpi_small_came_up_with_nothing_on_is_stopped_before_the_kernel() {
    /* On 832 MiB, with the kernel file and its segments in place, the copies
     * of the store (111 MiB) and the loader (15 MiB) would have left less
     * than nothing; with neither made the kernel had 17 MiB. */
    let least = least_mib(830, 17).expect("stopped");
    assert!(least > 830);
    let held = 830 - 17;
    assert!(least - held >= need_mib(least));
    assert!(least - 1 - held < need_mib(least - 1), "the least, not more");
}

#[test]
fn the_least_named_is_the_least_the_system_starts_in() {
    for (ram, free) in [(512, 0), (1024, 100), (1088, 146), (1600, 700), (4096, 900), (8192, 1000)]
    {
        let Some(least) = least_mib(ram, free) else { panic!("{ram} {free} starts") };
        let held = ram - free;
        assert!(least > ram, "{ram} {free}");
        assert!(least - held >= need_mib(least), "{ram} {free} {least}");
        assert!(least - 1 - held < need_mib(least - 1), "{ram} {free} {least}");
    }
    assert_eq!(least_mib(1088, 146), Some(1961), "the row memory-short-refused on the test image");
}

#[test]
fn the_check_comes_once_the_copies_are_made_and_before_the_handoff() {
    let pipeline = include_str!("../../src/entry/pipeline.rs");
    let copies = pipeline.find("let mut install = install_source(").expect("copies");
    let check = pipeline.find("super::room::hold_or_stop(&mut st);").expect("check");
    let handoff = pipeline.find("run_handoff_prepare(").expect("handoff");
    assert!(copies < check && check < handoff);
    let room = include_str!("../../src/entry/room.rs");
    assert!(room.contains("let Some(least) = least_mib(ram, free) else { return };"));
    assert!(room.contains("format!(\"Too little memory: {ram} MiB here, {least} MiB needed\")"));
    assert!(room.contains(
        "show_error_screen(reason.as_bytes());\n    fatal_reset(st, \"too little memory\");"
    ));
    let map = include_str!("../../src/loader/room/map.rs");
    assert!(map.contains("if d.ty == MemoryType::CONVENTIONAL {"), "free is what the kernel takes");
}
