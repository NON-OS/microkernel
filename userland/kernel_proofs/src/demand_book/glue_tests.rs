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

//! The fault path charges the thread group, before a frame is taken
//! (NKA-2026-052). The kernel sources are read as text.

const API: &str = include_str!("../../../../src/memory/paging/manager/api/faults.rs");
const HANDLER: &str = include_str!("../../../../src/memory/paging/manager/faults/handler.rs");
const DEMAND: &str = include_str!("../../../../src/memory/paging/manager/faults/demand.rs");
const CAP: &str = include_str!("../../../../src/memory/paging/manager/faults/demand_cap.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or(usize::MAX)
}

#[test]
fn the_group_is_the_process_not_the_thread() {
    let group = at(API, "crate::process::current_process_id().unwrap_or(0)");
    let call = at(API, "manager.handle_page_fault(virtual_addr, error_code, group, &PAGING_STATS)");
    assert!(group < call && call < usize::MAX, "the group is resolved and passed down");
    assert!(!API.contains("current_pid()"), "a thread id would give each thread a budget");
    assert!(HANDLER.contains("self.handle_demand_fault(virtual_addr, group, stats)"));
}

#[test]
fn a_fill_is_charged_after_the_present_check_and_before_the_frame() {
    let present = at(DEMAND, "if self.leaf_entry(virtual_addr).is_ok() {");
    let charge = at(DEMAND, "if !super::demand_cap::charge(group) {");
    let frame = at(DEMAND, "frame_alloc::allocate_frame()");
    assert!(present < charge && charge < frame && frame < usize::MAX, "check, charge, then frame");
    assert!(CAP.contains("BUDGET.lock().charge(group,"), "the book is the one charged");
}
