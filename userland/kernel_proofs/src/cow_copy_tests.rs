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
//! A copy-on-write fault copies the page it faulted in, from the page
//! frame: translating the faulting address gave that frame plus the fault
//! offset, and a 4 KiB copy from there was shifted and read on into the next
//! physical frame. The new frame is taken only once the page translates, and
//! goes back when it cannot be mapped.

const COW: &str = include_str!("../../../src/memory/paging/manager/faults/cow.rs");

fn body() -> String {
    let at = COW.find("fn handle_cow_fault(").expect("the CoW handler");
    COW[at..].split_whitespace().collect()
}

#[test]
fn the_copy_reads_the_pages_own_frame() {
    let b = body();
    let translate = b.find("self.translate_address(VirtAddr::new(page_addr))?").expect("by the page");
    let take = b.find("frame_alloc::allocate_frame()").expect("the new frame");
    let copy = b.find("copy_nonoverlapping(").expect("the copy");
    assert!(translate < take && take < copy, "translated, then taken, then copied");
    assert!(!b.contains("translate_address(virtual_addr)"), "never by the faulting address");
}

#[test]
fn a_frame_that_cannot_be_mapped_goes_back() {
    let b = body();
    let map = b.find("letmapped=self.map_page(").expect("the map");
    let back = b.find("frame_alloc::deallocate_frame(new_frame)").expect("given back");
    assert!(map < back && b.contains("ifmapped.is_err(){"));
}
