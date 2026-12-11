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

use super::reap_evict::{evictee, Kept, PER_PARENT, TOTAL};

/// The log as record() keeps it: evict, then keep.
fn keep(log: &mut Vec<Kept>, pid: u32, parent: u32, thread: bool) {
    let order = log.iter().map(|k| k.2 + 1).max().unwrap_or(0);
    if let Some(p) = evictee(log, parent) {
        log.retain(|k| k.0 != p);
    }
    log.push((pid, parent, order, thread));
}

/// The finding case: the child of a parent ends, then 65 tasks of other
/// parents end; the MkWait of the parent still finds its child.
#[test]
fn a_child_outlives_any_number_of_other_parents_exits_under_the_total() {
    let mut log = Vec::new();
    keep(&mut log, 100, 1, false);
    for i in 0..(TOTAL as u32 - 1) {
        keep(&mut log, 1000 + i, 2 + i % 7, i % 3 == 0);
        assert!(log.iter().any(|k| k.0 == 100), "lost after {} other exits", i + 1);
    }
}

#[test]
fn a_parent_over_its_share_loses_its_own_oldest_and_threads_first() {
    let mut log = Vec::new();
    keep(&mut log, 100, 1, false);
    for i in 0..PER_PARENT as u32 {
        keep(&mut log, 200 + i, 9, i == 5);
    }
    assert_eq!(log.iter().filter(|k| k.1 == 9).count(), PER_PARENT, "at its share, nothing went");
    keep(&mut log, 300, 9, false);
    assert!(!log.iter().any(|k| k.0 == 205), "past it, parent 9's thread went first");
    keep(&mut log, 301, 9, false);
    assert!(!log.iter().any(|k| k.0 == 200), "then its oldest process");
    assert!(log.iter().any(|k| k.0 == 100), "another parent's child kept");
    assert_eq!(log.iter().filter(|k| k.1 == 9).count(), PER_PARENT);
}

#[test]
fn the_whole_log_never_passes_its_total_and_no_parent_its_share() {
    let mut log = Vec::new();
    for i in 0..3 * TOTAL as u32 {
        keep(&mut log, i, i % 40, i % 5 == 0);
        assert!(log.len() <= TOTAL);
        assert!((0..40).all(|p| log.iter().filter(|k| k.1 == p).count() <= PER_PARENT));
    }
}

#[test]
fn record_asks_the_rule_before_it_keeps() {
    let src = include_str!("../../../../src/process/exit/reap_log.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    assert!(at("evictee(&kept, parent)") < at("log.insert(pid, (parent, code, order, thread));"));
    assert!(!src.contains("REAP_LOG_CAP"));
}
