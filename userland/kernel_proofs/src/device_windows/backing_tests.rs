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

//! The paths that back a page without the broker, held to refusing the
//! the windows of broker (NKA-2026-041): a not-present fault there is never
//! filled, and the MkPeerMap of a supervisor never maps there. Teardown and scrub
//! leave every page in the windows to the broker by its address, so a page
//! one of these paths had backed there was never zeroed or freed.

const DEMAND: &str = include_str!("../../../../src/memory/paging/manager/faults/demand_refuse.rs");
const PEER_MAP: &str = include_str!("../../../../src/process/foreign/peer_map.rs");
const LOAD: &str = include_str!("../../../../src/elf/loader/core/load_segment/run.rs");

#[test]
fn a_fault_in_a_window_is_refused_before_it_is_filled() {
    let body = &DEMAND[DEMAND.find("pub(super) fn refused(").expect("refused")..];
    let check = body
        .find("crate::hardware::broker::touches_device_window(page, PAGE_SIZE_4K as u64)")
        .expect("the windows asked");
    let foreign = body.find("crate::process::foreign::is_foreign(pid)").expect("the last rule");
    assert!(check < foreign);
    assert!(body.contains("let page = addr & !(PAGE_SIZE_4K as u64 - 1);"));
}

#[test]
fn a_peer_map_span_in_a_window_is_refused() {
    let span = &PEER_MAP[PEER_MAP.find("fn span_ok(").expect("span_ok")..];
    let span = &span[..span.find("\n}\n").expect("its end")];
    assert!(span.contains("&& !crate::hardware::broker::touches_device_window(addr, len)"));
    let call = PEER_MAP.find("if !span_ok(addr, len)").expect("the span asked");
    let lazy = PEER_MAP.find("super::lazy::mark(").expect("the lazy mark");
    assert!(call < lazy, "a lazy span is marked before it is asked");
}

#[test]
fn the_loader_asks_before_it_takes_a_frame() {
    let ask = LOAD.find("touches_device_window(plan.aligned_start, span)").expect("the windows asked");
    let page = LOAD.find("populate_page(").expect("a page backed");
    assert!(ask < page);
}
