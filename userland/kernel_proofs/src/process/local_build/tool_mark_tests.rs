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
//! rooted unless it is live and holds the whole store.

use alloc::string::String;

use super::pcb_hold::rooted_by;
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
