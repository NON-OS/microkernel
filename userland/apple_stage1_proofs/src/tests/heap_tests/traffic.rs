// NONOS Operating System (AGPL-3.0-or-later)
//! Random allocation traffic: no overlap, contents kept, use counted, and the
//! arena whole again after; and the arena placed on the page above iBoot
//! data.

use super::*;

#[test]
fn random_traffic_never_overlaps_and_frees_back_whole() {
    const SIZE: usize = 1 << 20;
    let mut a = Arena::new(SIZE);
    let base = a.base();
    for seed in 1..=40u64 {
        let mut h = a.heap();
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut live: Vec<(usize, Layout, u8)> = Vec::new();
        for step in 0..3000 {
            if live.is_empty() || rng.below(5) < 3 {
                let size = match rng.below(4) {
                    0 => rng.below(17) as usize,
                    1 => rng.below(300) as usize,
                    2 => rng.below(5000) as usize,
                    _ => rng.below(60_000) as usize,
                };
                let align = 1usize << rng.below(13);
                let layout = Layout::from_size_align(size, align).unwrap();
                let Some(p) = h.alloc(layout) else { continue };
                let p = p.as_ptr() as usize;
                assert_eq!(p % align, 0, "seed {seed} step {step}");
                let len = size.max(1);
                assert!(p >= base && p + len <= base + SIZE);
                for &(q, l, _) in &live {
                    let ql = l.size().max(1);
                    assert!(p + len <= q || q + ql <= p, "seed {seed} step {step}: overlap");
                }
                let tag = rng.next() as u8;
                // SAFETY: the block is this test to write.
                unsafe { core::ptr::write_bytes(p as *mut u8, tag, size) };
                live.push((p, layout, tag));
            } else {
                let i = rng.below(live.len() as u64) as usize;
                let (p, layout, tag) = live.swap_remove(i);
                // SAFETY: still held, so the heap has not touched it.
                // SAFETY: `p` is a live block of `layout.size()` bytes from this heap,
                // still held, so nothing else writes it.
                let bytes = unsafe { core::slice::from_raw_parts(p as *const u8, layout.size()) };
                assert!(
                    bytes.iter().all(|b| *b == tag),
                    "seed {seed} step {step}: contents changed"
                );
                // SAFETY: `p` came from this heap `alloc` with `layout`, left `live`
                // just now, and is not used again.
                unsafe { h.dealloc(core::ptr::NonNull::new(p as *mut u8).unwrap(), layout) };
            }
            let held: usize = live.iter().map(|(_, l, _)| l.size().max(16).div_ceil(16) * 16).sum();
            assert_eq!(h.used(), held);
            let free = blocks(&h);
            for w in free.windows(2) {
                assert!(w[0].0 + w[0].1 < w[1].0, "in order, and merged when touching");
            }
            assert!(free.iter().map(|b| b.1).sum::<usize>() + held <= SIZE);
        }
        while let Some((p, layout, _)) = live.pop() {
            // SAFETY: `p` came from this heap `alloc` with `layout`, left `live`
            // just now, and is not used again.
            unsafe { h.dealloc(core::ptr::NonNull::new(p as *mut u8).unwrap(), layout) };
        }
        assert_eq!(blocks(&h), vec![(base, SIZE)], "seed {seed}");
        assert!(h.peak() > 0 && h.used() == 0);
    }
}

#[test]
fn the_arena_starts_at_the_page_above_iboots_data() {
    assert_eq!(place(RAM + 0x0123_4567, 64 * MIB, RAM, RAM_END, &[]), Some(RAM + 0x0123_8000));
    assert_eq!(place(RAM + 0x0400_0000, 64 * MIB, RAM, RAM_END, &[]), Some(RAM + 0x0400_0000));
    assert_eq!(place(0, MIB, RAM, RAM_END, &[]), Some(RAM), "never below RAM");
}
