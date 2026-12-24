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
//! A guarded allocation maps every page but the one below it, and an
//! overrun of the stack runs into that page, which nothing maps: so it
//! faults at its first byte instead of writing the stack below. A failure
//! part way gives back every page it mapped and the whole range.

use super::allocator::api::mapping::{mapped, refuse_at};
use super::allocator::api::release::released;
use super::allocator::api::stats::{given_back, ranges};
use super::allocator::api::{allocate_guarded, free_guarded};
use super::error::BuddyAllocError;
use crate::memory::addr::VirtAddr;
use crate::memory::frame_alloc::{freed, refuse_from};

const PAGE: u64 = 4096;

fn bytes(at: u64, len: u64) -> &'static [u8] {
    // SAFETY: `at` lies in a range the vmap stand-in leaked, `len` within it.
    unsafe { core::slice::from_raw_parts(at as *const u8, len as usize) }
}

#[test]
fn every_page_but_the_guard_below_is_mapped_and_cleared() {
    for count in [1usize, 2, 8] {
        let before = mapped().len();
        let base = allocate_guarded(count).expect("a stack").as_u64();
        let (range, size) = *ranges().last().expect("a range");
        assert_eq!(size as u64, (count as u64 + 1) * PAGE, "one page more than the stack");
        assert_eq!(base, range + PAGE, "the stack starts a page above its range");
        let pages: Vec<u64> = mapped()[before..].iter().map(|(va, _)| *va).collect();
        let want: Vec<u64> = (0..count as u64).map(|i| base + i * PAGE).collect();
        assert_eq!(pages, want, "{count}: the pages of the stack, each once");
        assert!(!pages.contains(&range), "the guard page is never mapped");
        assert!(bytes(base, count as u64 * PAGE).iter().all(|&b| b == 0), "the stack is cleared");
        assert!(bytes(range, PAGE).iter().all(|&b| b == 0xEE), "nothing is written to the guard");
    }
}

#[test]
fn a_frame_refused_part_way_gives_back_what_was_mapped() {
    refuse_from(3);
    assert_eq!(allocate_guarded(8).err(), Some(BuddyAllocError::FrameAllocationFailed));
    let (range, _) = *ranges().last().expect("a range");
    assert_eq!(released(), [(range, range + PAGE, 3, true)], "the 3 pages mapped, frames and all");
    assert!(given_back().is_empty());
}

#[test]
fn a_frame_refused_first_gives_the_range_back_whole() {
    refuse_from(0);
    assert_eq!(allocate_guarded(4).err(), Some(BuddyAllocError::FrameAllocationFailed));
    let (range, _) = *ranges().last().expect("a range");
    assert_eq!(given_back(), [range]);
    assert!(released().is_empty() && mapped().is_empty());
}

#[test]
fn a_page_that_cannot_be_mapped_gives_its_frame_back_and_undoes_the_rest() {
    refuse_at(2);
    assert_eq!(allocate_guarded(5).err(), Some(BuddyAllocError::MappingFailed));
    let (range, _) = *ranges().last().expect("a range");
    let third_frame = 0x10_0000 + 2 * PAGE;
    assert_eq!(freed(), [third_frame], "the frame of the page refused");
    assert_eq!(released(), [(range, range + PAGE, 2, true)]);
}

#[test]
fn a_count_of_nothing_or_past_the_address_space_asks_for_no_range() {
    assert_eq!(allocate_guarded(0).err(), Some(BuddyAllocError::InvalidPageCount));
    assert_eq!(allocate_guarded(usize::MAX).err(), Some(BuddyAllocError::Overflow));
    assert_eq!(allocate_guarded(usize::MAX / 4096).err(), Some(BuddyAllocError::Overflow));
    assert!(ranges().is_empty());
}

#[test]
fn a_freed_stack_is_cleared_and_its_guard_goes_back_with_it() {
    let base = allocate_guarded(3).expect("a stack");
    // SAFETY: the stack's 3 pages are host memory the stand-in leaked.
    unsafe { core::ptr::write_bytes(base.as_mut_ptr::<u8>(), 0x5A, 3 * PAGE as usize) };
    assert_eq!(free_guarded(base, 3), Ok(()));
    assert!(bytes(base.as_u64(), 3 * PAGE).iter().all(|&b| b == 0), "what the stack held is gone");
    assert_eq!(released(), [(base.as_u64() - PAGE, base.as_u64(), 3, true)]);
    assert_eq!(free_guarded(VirtAddr::new(0x100), 1).err(), Some(BuddyAllocError::InvalidAddress));
}

#[test]
fn a_kernel_stack_is_taken_guarded_and_refused_if_its_guard_reads_as_mapped() {
    let path =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/kernel_core/process_spawn/kernel_stack.rs");
    let src: String = std::fs::read_to_string(path)
        .expect("source")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let take = src.find("allocate_guarded(KERNEL_STACK_PAGES)").expect("taken guarded");
    let guard =
        src.find("letguard=VirtAddr::new(base.as_u64()-PAGE_SIZEasu64);").expect("the guard below");
    let check = src
        .find("ifcrate::memory::paging::manager::translate_address(guard).is_some(){")
        .expect("the guard is read");
    let refuse = src.find("let_=free_guarded(base,KERNEL_STACK_PAGES);").expect("given back");
    let store = src.find("pcb.kernel_stack_top.store(top_aligned").expect("handed out");
    assert!(take < guard && guard < check && check < refuse && refuse < store);
}
