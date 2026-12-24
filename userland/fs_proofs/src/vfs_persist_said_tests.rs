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

//! A refused persist on an amnesic boot is said once per program, naming
//! its pid, and then counted: the count is said at the 100th refusal and
//! each power of ten on. The refusal itself is unchanged (vfs_persist_rule).

use nonos_libc::take_debug_lines;

use crate::vfs_handlers::persist_said::{refused, CALLERS};
use crate::vfs_handlers::persist_said_rule::said_at;

const GATE: &str = include_str!("../../capsule_vfs/src/server/handlers/persist_gate.rs");
const PERSIST: &str = include_str!("../../capsule_vfs/src/server/handlers/store_persist.rs");

fn lines() -> Vec<String> {
    take_debug_lines().into_iter().map(|l| String::from_utf8(l).expect("text")).collect()
}

#[test]
fn the_count_is_said_at_one_then_the_100th_and_each_power_of_ten() {
    let said: Vec<u64> = (1..=200_000).filter(|&n| said_at(n)).collect();
    assert_eq!(said, [1, 100, 1_000, 10_000, 100_000]);
    assert!(!said_at(0) && !said_at(10), "ten is not yet said");
    assert!(said_at(10_000_000_000_000_000_000), "the largest power of ten in 64 bits");
    assert!(!said_at(u64::MAX) && !said_at(10_000_000_000_000_000_001));
}

// One test, in order: the slots are the process's, and a test that filled
// them beside another would move that one's pids to the others' count.
#[test]
fn each_program_is_said_once_then_counted_and_the_others_share_a_count() {
    let _ = lines();
    let pid = 0x5EED_0001;
    (0..1_500).for_each(|_| refused(pid));
    let said = lines();
    assert_eq!(said.len(), 3, "the first, the 100th and the 1000th: {said:?}");
    assert!(said.iter().all(|l| l.starts_with("[VFS] refused persist: amnesic boot (pid ")));
    assert!(said[0].contains(&format!("(pid {pid}); its next refusals")), "{said:?}");
    assert!(said[1].contains("; 100 refusals this boot"), "{said:?}");
    assert!(said[2].contains("; 1000 refusals this boot"), "{said:?}");

    // A second program has its own first line, whatever the first one did.
    refused(0x5EED_0002);
    let said = lines();
    assert_eq!(said.len(), 1);
    assert!(said[0].contains("(pid 1592590338); its next refusals"), "{said:?}");

    // Past the first CALLERS programs, the rest share one count.
    for p in 0..2 * CALLERS as u32 {
        refused(0x5EED_1000 + p);
    }
    let said = lines();
    assert!(said.iter().any(|l| l.contains("one of the programs past the first 32")), "{said:?}");
    assert!(said.iter().all(|l| l.starts_with("[VFS] refused persist: amnesic boot (pid ")));
    assert!(said.len() < 2 * CALLERS, "the others are not each said: {}", said.len());
}

#[test]
fn the_gate_counts_the_asking_program_and_still_refuses() {
    assert!(GATE.contains("super::persist_said::refused(pid);\n    Err(EACCES)"));
    assert!(!GATE.contains("debug_line"), "the gate says nothing of its own");
    assert!(PERSIST.contains("require_persistent(&data, pid)"), "the program, not a thread");
}
