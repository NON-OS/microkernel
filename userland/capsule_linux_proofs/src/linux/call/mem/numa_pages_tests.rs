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

//! move_pages on the one node a guest sees: each page is answered where it
//! is in the address space of the caller, a node other than 0 is not there
//! to move to, and what Linux refuses is refused in its order.

use core::cell::RefCell;

use super::numa_pages::move_pages;
use crate::linux::abi::errno::fail;
use crate::linux::guest::memory::Memory;
use crate::linux::guest::Region;

const BASE: u64 = 0x1000;
const PAGES: u64 = BASE;
const NODES: u64 = BASE + 0x40;
const STATUS: u64 = BASE + 0x80;
const OWN: u64 = 7;

struct Mem(RefCell<Vec<u8>>);

impl Memory for Mem {
    fn read_at(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        let from = usize::try_from(at.checked_sub(BASE)?).ok()?;
        self.0.borrow().get(from..from.checked_add(len)?).map(<[u8]>::to_vec)
    }

    fn write_at(&self, at: u64, bytes: &[u8]) -> i64 {
        let from = at.wrapping_sub(BASE) as usize;
        let mut raw = self.0.borrow_mut();
        let span = raw.get_mut(from..from.saturating_add(bytes.len()));
        span.map_or(-14, |s| (s.copy_from_slice(bytes), bytes.len() as i64).1)
    }
}

/// Three pages asked about: one backed, one reserved, one in no mapping.
fn mem(nodes: [i32; 3]) -> Mem {
    let mut raw = vec![0x55u8; 0xC0];
    for (i, page) in [0x10_0000u64, 0x20_0123, 0x30_0000].iter().enumerate() {
        raw[i * 8..i * 8 + 8].copy_from_slice(&page.to_le_bytes());
        raw[0x40 + i * 4..0x44 + i * 4].copy_from_slice(&nodes[i].to_le_bytes());
    }
    Mem(RefCell::new(raw))
}

/// A backed span of two pages at 1 MiB and a reserved one at 2 MiB.
fn spans() -> [Region; 2] {
    let span = |at, len, backed| Region { at, len, backed, ..Region::default() };
    [span(0x10_0000, 0x2000, true), span(0x20_0000, 0x1000, false)]
}

fn status(m: &Mem) -> Vec<i32> {
    let raw = m.0.borrow();
    raw[0x80..0x8C].chunks(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()
}

#[test]
fn each_page_is_answered_where_it_is() {
    let m = mem([0; 3]);
    assert_eq!(move_pages(&m, &spans(), OWN, [0, 3, PAGES, 0, STATUS, 0]), 0);
    assert_eq!(status(&m), [0, -2, -14], "node 0, -ENOENT, -EFAULT");
    assert_eq!(m.0.borrow()[0x8C], 0x55, "three statuses and no more");
    let m = mem([0; 3]);
    assert_eq!(move_pages(&m, &spans(), OWN, [OWN, 3, PAGES, NODES, STATUS, 2]), 0);
    assert_eq!(status(&m), [0, -2, -14], "a move to node 0 leaves each page there");
}

#[test]
fn a_node_that_is_not_there_is_enodev() {
    let m = mem([0, 1, 0]);
    assert_eq!(move_pages(&m, &spans(), OWN, [0, 3, PAGES, NODES, STATUS, 2]), fail(19));
    assert_eq!(status(&m)[0], 0, "the page before it was answered");
    let below = mem([-1, 0, 0]);
    assert_eq!(move_pages(&below, &spans(), OWN, [0, 3, PAGES, NODES, STATUS, 2]), fail(19));
}

#[test]
fn what_linux_refuses_is_refused_in_its_order() {
    let m = mem([0; 3]);
    let call = |pid, flags| move_pages(&m, &spans(), OWN, [pid, 3, PAGES, 0, STATUS, flags]);
    assert_eq!(call(8, 1), fail(22), "flags before the pid");
    assert_eq!(call(8, 8), fail(22));
    assert_eq!(call(0, 4), fail(1), "MPOL_MF_MOVE_ALL needs CAP_SYS_NICE");
    assert_eq!(call(-1i32 as u32 as u64, 0), fail(3), "a pid below zero names no process");
    assert_eq!(call(8, 0), fail(1), "another process");
    assert_eq!(status(&m), [0x5555_5555; 3], "nothing written by a refused call");
}

#[test]
fn an_array_out_of_reach_is_efault() {
    let m = mem([0; 3]);
    assert_eq!(move_pages(&m, &spans(), OWN, [0, 3, 0, 0, STATUS, 0]), fail(14), "pages");
    assert_eq!(move_pages(&m, &spans(), OWN, [0, 3, PAGES, 8, STATUS, 2]), fail(14), "nodes");
    assert_eq!(move_pages(&m, &spans(), OWN, [0, 3, PAGES, 0, 0, 0]), fail(14), "status");
    assert_eq!(move_pages(&m, &spans(), OWN, [0, u64::MAX, PAGES, 0, STATUS, 0]), fail(14));
}

#[test]
fn a_span_holds_its_first_address_and_not_the_one_past_its_last() {
    let m = mem([0; 3]);
    for (pages, found) in [
        ([0x10_0000u64, 0x10_1FFF, 0x10_2000], [0, 0, -14]),
        ([0x0F_FFFF, 0x20_0000, 0x20_1000], [-14, -2, -14]),
    ] {
        let raw: Vec<u8> = pages.iter().flat_map(|p| p.to_le_bytes()).collect();
        m.0.borrow_mut()[..24].copy_from_slice(&raw);
        assert_eq!(move_pages(&m, &spans(), OWN, [0, 3, PAGES, 0, STATUS, 0]), 0);
        assert_eq!(status(&m), found, "{pages:x?}");
    }
}
