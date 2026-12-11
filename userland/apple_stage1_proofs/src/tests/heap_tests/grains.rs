// NONOS Operating System (AGPL-3.0-or-later)
//! Heap grains: a fresh arena as one free block, trimmed to whole 16-byte
//! grains, small sizes rounded up, and alignment splitting off a free front.

use super::*;

#[test]
fn a_fresh_arena_is_one_free_block() {
    let mut a = Arena::new(1 << 16);
    let h = a.heap();
    assert_eq!(blocks(&h), vec![(a.base(), 1 << 16)]);
    assert_eq!((h.used(), h.peak(), h.capacity()), (0, 0, 1 << 16));
}

#[test]
fn an_arena_is_trimmed_in_to_whole_grains() {
    let mut a = Arena::new(1 << 12);
    let base = a.base();
    // SAFETY: the range lies inside `a` buffer, owned by this test and
    // used by nothing but the heap made over it.
    let h = unsafe { Heap::new(base + 3, (1 << 12) - 3 - 5) };
    assert_eq!(blocks(&h), vec![(base + 16, (1 << 12) - 32)]);
    // SAFETY: the range lies inside `a` buffer and trims to no grain, so
    // the heap never touches it.
    let h = unsafe { Heap::new(base + 1, 14) };
    assert_eq!((h.capacity(), blocks(&h).len()), (0, 0));
    let _ = &mut a;
}

#[test]
fn small_and_odd_sizes_take_whole_grains() {
    let mut a = Arena::new(1 << 12);
    let mut h = a.heap();
    let p = h.alloc(Layout::from_size_align(1, 1).unwrap()).unwrap();
    assert_eq!(h.used(), 16);
    let q = h.alloc(Layout::from_size_align(17, 8).unwrap()).unwrap();
    assert_eq!(h.used(), 48);
    assert_eq!(q.as_ptr() as usize - p.as_ptr() as usize, 16, "first fit, packed");
    let z = h.alloc(Layout::from_size_align(0, 1).unwrap()).unwrap();
    assert_eq!(h.used(), 64, "a zero-sized request still takes a grain of its own");
    assert_ne!(z, q);
}

#[test]
fn alignment_splits_off_a_free_front() {
    let mut a = Arena::new(1 << 16);
    let base = a.base();
    let mut h = a.heap();
    let small = Layout::from_size_align(16, 16).unwrap();
    let s = h.alloc(small).unwrap();
    let page = Layout::from_size_align(100, 4096).unwrap();
    let p = h.alloc(page).unwrap().as_ptr() as usize;
    assert_eq!(p % 4096, 0);
    assert!(p > base);
    let free = blocks(&h);
    assert_eq!(free[0], (base + 16, p - base - 16), "the front, free");
    assert_eq!(free[1].0, p + 112, "the back, free");
    // Freeing both brings the arena back whole.
    // SAFETY: `s` came from this heap `alloc` with `small`, and is not
    // used again, as `dealloc` asks.
    unsafe { h.dealloc(s, small) };
    // SAFETY: `p` came from this heap `alloc` with `page`, and is not
    // used again, as `dealloc` asks.
    unsafe { h.dealloc(core::ptr::NonNull::new(p as *mut u8).unwrap(), page) };
    assert_eq!(blocks(&h), vec![(base, 1 << 16)]);
    assert_eq!(h.used(), 0);
}
