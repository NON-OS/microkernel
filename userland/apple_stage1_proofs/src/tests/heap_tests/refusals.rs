// NONOS Operating System (AGPL-3.0-or-later)
//! Heap refusals: a request no free block holds, fragmentation included, and
//! a size too large to round up.

use super::*;

#[test]
fn a_request_no_block_holds_is_refused() {
    let mut a = Arena::new(1 << 12);
    let mut h = a.heap();
    assert!(h.alloc(Layout::from_size_align((1 << 12) + 1, 16).unwrap()).is_none());
    let all = Layout::from_size_align(1 << 12, 16).unwrap();
    let p = h.alloc(all).unwrap();
    assert!(blocks(&h).is_empty());
    assert!(h.alloc(Layout::new::<u8>()).is_none(), "nothing left");
    // SAFETY: `p` came from this heap `alloc` with `all`, and is not
    // used again, as `dealloc` asks.
    unsafe { h.dealloc(p, all) };
    // Fragmented: two free grains apart do not make a two-grain block.
    let g = Layout::from_size_align(16, 16).unwrap();
    let ps: Vec<_> = (0..256).map(|_| h.alloc(g).unwrap()).collect();
    // SAFETY: `ps[10]` came from this heap `alloc` with `g`, and is not
    // used again, as `dealloc` asks.
    unsafe { h.dealloc(ps[10], g) };
    // SAFETY: `ps[12]` came from this heap `alloc` with `g`, and is not
    // used again, as `dealloc` asks.
    unsafe { h.dealloc(ps[12], g) };
    assert!(h.alloc(Layout::from_size_align(32, 16).unwrap()).is_none());
    // SAFETY: `ps[11]` came from this heap `alloc` with `g`, and is not
    // used again, as `dealloc` asks.
    unsafe { h.dealloc(ps[11], g) };
    assert!(h.alloc(Layout::from_size_align(48, 16).unwrap()).is_some(), "merged across");
}

#[test]
fn a_request_too_large_to_round_is_refused() {
    let mut a = Arena::new(1 << 12);
    let mut h = a.heap();
    let huge = Layout::from_size_align(isize::MAX as usize - 7, 8).unwrap();
    assert!(h.alloc(huge).is_none());
    assert_eq!(blocks(&h).len(), 1);
}
