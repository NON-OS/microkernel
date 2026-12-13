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

//! The predicates of a start (src/process/core/tool_mark.rs): a pid is
//! rooted unless it is live and holds the whole store; it is a tool, started
//! by someone, only while its record is live and says so.

use alloc::string::String;

use core::sync::atomic::Ordering;

use super::pcb_hold::{rooted_by, LocalHold};
use super::{body, MARK};

#[test]
fn only_the_whole_store_reads_as_unrooted() {
    assert!(rooted_by(&None), "a pid with no live record reads as rooted");
    assert!(rooted_by(&Some(Some(String::from("/tmp/cc/1.1")))));
    assert!(!rooted_by(&Some(None)), "the whole store is the one unrooted shape");
}

#[test]
fn the_predicate_reads_a_live_record_or_none() {
    let live = body(MARK, "pub(super) fn live(");
    assert!(live.contains("ProcessState::Zombie(_) | ProcessState::Terminated(_)"));
    assert!(live.contains("return None;"), "an ended record is no record");
    let rooted = body(MARK, "pub fn rooted(");
    assert!(rooted.contains("rooted_by(&file_root(pid))"), "{rooted}");
    let current = body(MARK, "pub fn current_is_rooted(");
    assert!(current.contains("current_pid().map_or(true, rooted)"), "no pid reads as rooted");
}

#[test]
fn a_missing_or_ended_record_is_no_tool_and_started_by_no_one() {
    let tool = body(MARK, "pub fn tool(");
    assert!(tool.contains("live(pid).is_some_and(|p| p.hold.tool.load(Ordering::Acquire))"));
    let by = body(MARK, "pub fn started_by(");
    assert!(by.contains("live(pid).and_then(|p| *p.hold.started_by.lock())"), "{by}");
    let fresh = LocalHold::unmarked();
    assert!(!fresh.tool.load(Ordering::Acquire), "a record starts with no tool mark");
    assert_eq!(*fresh.started_by.lock(), None, "and started by no one");
}
