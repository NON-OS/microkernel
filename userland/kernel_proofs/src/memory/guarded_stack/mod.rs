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
//! The guarded allocation every x86_64 kernel stack is taken by,
//! `allocate_guarded` and `free_guarded` of src/memory/buddy_alloc as they
//! ship, over stand-ins for the range of the vmap window, the mapping of a
//! page and the release of a range, each of which records what it was asked.

#[path = "../../../../../src/memory/buddy_alloc/constants/mod.rs"]
pub mod constants;
#[path = "../../../../../src/memory/buddy_alloc/error/mod.rs"]
pub mod error;

#[path = "../../../../../src/memory/buddy_alloc/allocator"]
pub mod allocator {
    pub mod api {
        mod guarded;

        pub use guarded::{allocate_guarded, free_guarded};

        pub mod mapping {
            use super::super::super::error::{BuddyAllocError, BuddyAllocResult};
            use crate::memory::addr::{PhysAddr, VirtAddr};
            use std::cell::{Cell, RefCell};

            thread_local! {
                static MAPPED: RefCell<Vec<(u64, u64)>> = const { RefCell::new(Vec::new()) };
                static REFUSE_AT: Cell<usize> = const { Cell::new(usize::MAX) };
            }

            pub(in super::super) fn map_page(
                virt: VirtAddr,
                phys: PhysAddr,
            ) -> BuddyAllocResult<()> {
                let n = MAPPED.with(|m| m.borrow().len());
                if n == REFUSE_AT.with(Cell::get) {
                    REFUSE_AT.with(|r| r.set(usize::MAX));
                    return Err(BuddyAllocError::MappingFailed);
                }
                MAPPED.with(|m| m.borrow_mut().push((virt.as_u64(), phys.as_u64())));
                Ok(())
            }

            /// Every page mapped on this thread, with its frame.
            pub fn mapped() -> Vec<(u64, u64)> {
                MAPPED.with(|m| m.borrow().clone())
            }

            /// Refuse the mapping asked for after `n` succeeded.
            pub fn refuse_at(n: usize) {
                REFUSE_AT.with(|r| r.set(n));
            }
        }

        pub mod release {
            use super::super::super::error::BuddyAllocResult;
            use crate::memory::addr::VirtAddr;
            use std::cell::RefCell;

            thread_local! {
                static RELEASED: RefCell<Vec<(u64, u64, usize, bool)>> = const { RefCell::new(Vec::new()) };
            }

            pub(in super::super) fn release_in(
                range: VirtAddr,
                addr: VirtAddr,
                count: usize,
                free_frames: bool,
            ) -> BuddyAllocResult<()> {
                RELEASED.with(|r| {
                    r.borrow_mut().push((range.as_u64(), addr.as_u64(), count, free_frames))
                });
                Ok(())
            }

            /// Each release on this thread: range, first page, pages, frames freed.
            pub fn released() -> Vec<(u64, u64, usize, bool)> {
                RELEASED.with(|r| r.borrow().clone())
            }
        }

        pub mod stats {
            use super::super::super::error::BuddyAllocResult;
            use crate::memory::addr::VirtAddr;
            use std::cell::RefCell;

            thread_local! {
                static RANGES: RefCell<Vec<(u64, usize)>> = const { RefCell::new(Vec::new()) };
                static GIVEN_BACK: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
            }

            /// A range of the vmap window: host memory, filled with 0xEE.
            pub struct Vmap;

            impl Vmap {
                pub fn allocate_range(
                    &mut self,
                    size: usize,
                    align: usize,
                ) -> BuddyAllocResult<VirtAddr> {
                    let block: &'static mut [u8] =
                        Box::leak(vec![0xEEu8; size + align].into_boxed_slice());
                    let at = block.as_ptr() as usize;
                    let start = at.next_multiple_of(align) as u64;
                    RANGES.with(|r| r.borrow_mut().push((start, size)));
                    Ok(VirtAddr::new(start))
                }

                pub fn deallocate_range(&mut self, addr: VirtAddr) -> BuddyAllocResult<()> {
                    GIVEN_BACK.with(|g| g.borrow_mut().push(addr.as_u64()));
                    Ok(())
                }
            }

            pub(in super::super) static VMAP_ALLOCATOR: spin::Mutex<Vmap> = spin::Mutex::new(Vmap);

            /// Each range asked for on this thread, and its size.
            pub fn ranges() -> Vec<(u64, usize)> {
                RANGES.with(|r| r.borrow().clone())
            }

            /// Each range given back whole on this thread.
            pub fn given_back() -> Vec<u64> {
                GIVEN_BACK.with(|g| g.borrow().clone())
            }
        }
    }
}

#[cfg(test)]
mod tests;
