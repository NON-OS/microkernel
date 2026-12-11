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

//! A frame is zeroed on free only once the allocator knows it is its own,
//! allocated and out of quarantine, and at its aligned base (NKA-2026-138).

const PHYS: &str = include_str!("../../../src/memory/phys/allocator/alloc.rs");
const MANAGER: &str = include_str!("../../../src/memory/frame_alloc/manager/alloc.rs");
const OPS: &str = include_str!("../../../src/memory/frame_alloc/types/ops.rs");

#[test]
fn the_allocator_checks_then_zeroes_then_frees() {
    let body = &PHYS[PHYS.find("fn deallocate_checked(").expect("the checked free")..];
    let at = |s: &str| body.find(s).unwrap_or(usize::MAX);
    let double = at("return Err(PhysAllocError::DoubleFree);");
    let quarantine = at("quarantine::holds(frame.addr(), PAGE_SIZE_U64)");
    let zero = at("zero_frame(frame);");
    let clear = at("bitmap::bit_clear(bptr, idx)");
    assert!(double < quarantine && quarantine < zero && zero < clear && clear < usize::MAX);
}

#[test]
fn the_frame_manager_frees_zeroed_at_the_aligned_base_and_zeroes_nothing_itself() {
    let free = &MANAGER[MANAGER.find("pub fn deallocate_frame(").expect("the free")..];
    let free = &free[..free.find("\n}\n").unwrap_or(free.len())];
    assert!(!free.contains("zero_frame"), "no zeroing before the checks");
    assert!(free.contains("dealloc(addr.align_down(FRAME_SIZE))"));
    assert!(OPS.contains("crate::memory::phys::free_zeroed(phys_frame)"));
}
