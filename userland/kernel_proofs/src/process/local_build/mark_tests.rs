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

//! The mark: set once, never cleared, and on every thread before it is
//! published.

use super::{at, body, BUILD, CHECK, HOLD, INBOX, LOCAL, PCB, PEERS, THREAD};

#[test]
fn every_pcb_starts_unmarked_and_nothing_clears_the_mark() {
    assert!(PCB.contains("pub hold: super::pcb_hold::LocalHold,"));
    assert!(BUILD.contains("hold: super::super::pcb_hold::LocalHold::unmarked(),"));
    assert!(body(HOLD, "impl LocalHold {").contains("local_build: AtomicBool::new(false),"));
    // The only store of the mark outside a thread's copy is a store of true.
    let stores: Vec<&str> = [LOCAL, THREAD, HOLD]
        .iter()
        .flat_map(|src| src.lines().filter(|l| l.contains("local_build.store(")))
        .collect();
    assert_eq!(stores.len(), 2, "{stores:?}");
    assert!(body(LOCAL, "pub fn mark_local_build").contains("local_build.store(true,"));
    for src in [PCB, BUILD, THREAD, LOCAL, HOLD, PEERS, CHECK, INBOX] {
        assert!(!src.contains("local_build.store(false"), "a store clears the mark");
    }
}

#[test]
fn a_thread_copies_the_mark_and_root_before_it_is_published() {
    let spawn = body(THREAD, "pub fn spawn_thread_parked(");
    let copy = at(spawn, "super::super::local_build::inherit(&pcb, &parent);");
    let publish = at(spawn, "PROCESS_TABLE.add(pcb);");
    assert!(copy < publish, "a thread is published before it carries the mark");
    let inherit = body(LOCAL, "pub(super) fn inherit(");
    assert!(inherit.contains("thread.hold.inherit_from(&parent.hold);"));
    let copy = body(HOLD, "impl LocalHold {");
    assert!(copy.contains("self.local_build.store(parent.local_build.load("));
    assert!(copy.contains("*self.file_root.lock() = parent.file_root.lock().clone();"));
    assert!(copy.contains("*self.tool_tree.lock() = *parent.tool_tree.lock();"));
}

#[test]
fn an_unknown_pid_reads_as_held() {
    let f = body(LOCAL, "pub fn is_local_build(");
    assert!(f.contains(".map_or(true,"), "a pid with no record must read as held");
}
