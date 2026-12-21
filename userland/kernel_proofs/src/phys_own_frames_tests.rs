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
//! The frame allocator manages a span its own bitmap and the kernel image
//! can lie in: the fallback spans and the preview arches' entries reserve
//! no gaps, and the bitmap comes from the bootstrap heap in the image. A
//! frame of either could be handed out, and zeroed, and then every frame
//! read free. phys_init now finds those frames first and reserves them
//! before anything allocates, and a second init, which forgot every frame
//! handed out under the first, is refused.

const HEAP_INIT: &str = include_str!("../../../src/memory/phys/allocator/heap_init.rs");
const INIT: &str = include_str!("../../../src/memory/phys/allocator/init.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn a_running_allocator_is_not_initialized_again() {
    let init = flat(INIT);
    let refuse = init
        .find("ifstate.is_initialized(){returnErr(PhysAllocError::AlreadyInitialized);}")
        .expect("init refuses");
    assert!(refuse < init.find("state.frame_start=").expect("before any field is set"));
    let heap = flat(HEAP_INIT);
    assert!(heap.contains(
        "iflocked(|s|s.is_initialized()){returnErr(PhysAllocError::AlreadyInitialized);}"
    ));
}

/// Init and the reservation of its own frames are one hold of the lock.
#[test]
fn its_own_frames_are_found_first_and_reserved_under_the_init_lock() {
    let heap = flat(HEAP_INIT);
    let found = heap.find("own_frames::own_frames(bitmap,bytes)").expect("found");
    let one = heap.find("locked(|state|{").expect("one hold");
    let init =
        heap.find("init_with_bitmap(state,managed_start,managed_end,bitmap,bytes)?").expect("init");
    let kept =
        heap.find("forframeinown{reserve_range(state,frame,frame+PAGE_SIZEasu64);}").expect("kept");
    assert!(found < one && one < init && init < kept);
    assert_eq!(heap.matches("locked(").count(), 2, "the early check and the one hold");
    assert!(heap.contains(
        "Noneifcfg!(target_arch=\"x86_64\")=>returnErr(PhysAllocError::InvalidBitmapPointer)"
    ));
}

const API: &str = include_str!("../../../src/memory/phys/allocator/api.rs");

/// The lock of the allocator is a plain spin lock: a handler on a cpu that holds
/// it, allocating, would spin for good. It is private to api.rs and taken in
/// one place, with interrupts off for as long as it is held.
#[test]
fn the_allocator_lock_is_held_only_with_interrupts_off() {
    let api = flat(API);
    assert!(api.contains("staticALLOCATOR:Mutex<Held>"));
    assert!(api.contains("typeHeld=(AllocatorState,usize,usize);"));
    assert!(!api.contains("pub(super)staticALLOCATOR"));
    assert_eq!(api.matches("ALLOCATOR.lock()").count(), 1, "one taker");
    assert!(api.contains("crate::arch::run_without_interrupts(||{letmutheld=ALLOCATOR.lock();"));
    assert!(api.contains(
        "fnlocked<R>(f:implFnOnce(&mutAllocatorState)->R)->R{locked_counted(|state,_|f(state))}"
    ));
}

const SETUP: &str = include_str!("../../../src/kernel_core/init/memory/setup.rs");

/// Interrupts are on by the time the boot inits the allocator, so the map
/// holes are reserved in the same hold of the lock as the init itself, and
/// the boot asks for that.
#[test]
fn the_maps_holes_are_reserved_in_the_init_hold() {
    let heap = flat(HEAP_INIT);
    let hold = heap.find("locked(|state|{").expect("one hold");
    let end = hold + heap[hold..].find("Ok(())})").expect("its end");
    let keep = heap.find("ifletSome(sorted)=usable{keep_usable_in(state,sorted);}").expect("holes");
    assert!(hold < keep && keep < end);
    assert!(flat(SETUP).contains(
        "crate::memory::phys::init_keeping(PhysAddr::new(start),PhysAddr::new(end),Some(&raw))"
    ));
    assert!(!flat(SETUP).contains("keep_usable("), "no second hold for the holes");
}
