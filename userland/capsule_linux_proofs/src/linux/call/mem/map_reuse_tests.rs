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

//! The freed spans a guest's next mappings reuse: newest first, what is left
//! of a span kept, KEEP at most for a process, and nothing kept once the
//! process has ended.

use super::map_reuse_table::{Table, KEEP};

const PAGE: u64 = 4096;

#[test]
fn a_freed_span_is_offered_again_newest_first_and_split() {
    let mut t = Table::new();
    t.freed(7, 0x1000_0000, 4 * PAGE);
    t.freed(7, 0x2000_0000, 4 * PAGE);
    assert_eq!(t.take(7, PAGE, |_, _| false), Some((0x2000_0000, PAGE)));
    assert_eq!(t.take(7, 3 * PAGE, |_, _| false), Some((0x2000_0000 + PAGE, 3 * PAGE)));
    assert_eq!(t.take(7, 4 * PAGE, |_, _| false), Some((0x1000_0000, 4 * PAGE)));
    assert_eq!(t.take(7, PAGE, |_, _| false), None);
}

#[test]
fn a_span_the_guest_holds_again_is_passed_over() {
    let mut t = Table::new();
    t.freed(7, 0x1000_0000, PAGE);
    assert_eq!(t.take(7, PAGE, |at, _| at == 0x1000_0000), None);
    assert_eq!(t.take(8, PAGE, |_, _| false), None, "another process's spans are not its");
}

#[test]
fn a_process_keeps_at_most_keep_spans() {
    let mut t = Table::new();
    for i in 0..(KEEP as u64 + 10) {
        t.freed(7, 0x1000_0000 + i * 2 * PAGE, PAGE);
    }
    let mut n = 0;
    while t.take(7, PAGE, |_, _| false).is_some() {
        n += 1;
    }
    assert_eq!(n, KEEP);
}

#[test]
fn an_ended_process_leaves_nothing() {
    let mut t = Table::new();
    for pid in 1..=10_000u32 {
        t.freed(pid, 0x1000_0000, PAGE);
        t.forget(pid);
    }
    assert_eq!(t.processes(), 0, "one entry per process ever run, before forget");
    t.freed(3, 0x1000_0000, PAGE);
    t.forget(3);
    assert_eq!(t.take(3, PAGE, |_, _| false), None);
}

/// The family forgets an ended process's spans where it ends the process,
/// beside its other per-process tables. Before this the table only grew: up
/// to KEEP spans for every process the family ever ran.
#[test]
fn the_family_forgets_a_process_where_it_ends_it() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../capsule_linux/src/linux/serve/family_reap_end.rs"
    ))
    .unwrap();
    let end = src.find("fn end_exited").expect("end_exited");
    let body = &src[end..];
    let removed = body.find("self.guests.remove(i)").expect("the process leaves the family");
    let forgot = body.find("forget_freed(gone.pid)").expect("its freed spans are forgotten");
    assert!(forgot > removed, "for the process that ended");
}
