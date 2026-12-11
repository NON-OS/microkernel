// NONOS Operating System (AGPL-3.0-or-later)
//! The memory map the stage hands the kernel, read back by the kernel
//! reader (efi_runs.rs): the free RAM it finds is the window iBoot leaves,
//! less every kept range rounded out to pages, and nothing kept, below the
//! window or above it is ever free; the largest run is the one it takes.

use crate::kernel_ram::efi_runs::from_efi;
use crate::ram_map::*;

const DRAM: (u64, u64) = (0x100_0000_0000, 0x6_0000_0000);
const TOP: u64 = 0x100_0800_0000;
const END: u64 = 0x105_F000_0000;
const STAGE: Kept = (0x100_0900_0000, 0x2_6abc, LOADER_DATA);
const FB: Kept = (0x105_E000_0000, 0x1A0_0000, RESERVED);

fn free_of(map: &Map) -> Vec<(u64, u64)> {
    let e = map.runs().iter().map(|r| (r.kind, r.start, r.pages(), r.attribute()));
    from_efi(e).runs().to_vec()
}

fn holds(runs: &[(u64, u64)], at: u64) -> bool {
    runs.iter().any(|&(s, e)| s <= at && at < e)
}

#[test]
fn the_runs_cover_dram_in_order_without_gaps() {
    let map = build(DRAM, (TOP, END), &[STAGE, FB]).unwrap();
    let runs = map.runs();
    assert_eq!(runs[0], Run { kind: RESERVED, start: DRAM.0, end: TOP });
    assert_eq!(runs.last().unwrap().end, DRAM.0 + DRAM.1);
    for w in runs.windows(2) {
        assert_eq!(w[0].end, w[1].start, "{w:?}");
        assert_ne!(w[0].kind, w[1].kind, "touching runs of one kind merge: {w:?}");
    }
}

#[test]
fn the_kernel_finds_the_window_less_what_is_kept() {
    let map = build(DRAM, (TOP, END), &[STAGE, FB]).unwrap();
    let stage_end = (STAGE.0 + STAGE.1 + PAGE - 1) & !(PAGE - 1);
    assert_eq!(free_of(&map), [(TOP, STAGE.0), (stage_end, FB.0), (FB.0 + FB.1, END)]);
}

#[test]
fn the_largest_free_run_is_the_one_between_the_stage_and_the_framebuffer() {
    let map = build(DRAM, (TOP, END), &[STAGE, FB]).unwrap();
    let e = map.runs().iter().map(|r| (r.kind, r.start, r.pages(), r.attribute()));
    let stage_end = (STAGE.0 + STAGE.1 + PAGE - 1) & !(PAGE - 1);
    assert_eq!(from_efi(e).largest(), Some((stage_end, FB.0)));
    assert_eq!(from_efi(core::iter::empty()).largest(), None, "no free RAM, no run");
}

#[test]
fn nothing_kept_or_outside_the_window_is_free() {
    let kept =
        [STAGE, FB, (0x100_0850_0123, 0x10, LOADER_DATA), (0x100_0000_4000, 0x1000, LOADER_DATA)];
    let map = build(DRAM, (TOP + 0x123, END - 1), &kept).unwrap();
    let free = free_of(&map);
    for &(b, l, _) in &kept {
        for at in [b, b + l - 1] {
            assert!(!holds(&free, at), "{at:#x} kept but free");
        }
    }
    for at in [DRAM.0, TOP, END - 1, END, DRAM.0 + DRAM.1 - 1] {
        assert!(!holds(&free, at), "{at:#x} outside the window but free");
    }
    assert!(free.iter().all(|&(s, e)| s % PAGE == 0 && e % PAGE == 0));
}

#[test]
fn overlapping_kept_ranges_merge_and_reserved_wins() {
    let a = (TOP + 0x10_0000, 0x10_0000, LOADER_DATA);
    let b = (TOP + 0x18_0000, 0x10_0000, RESERVED);
    let map = build(DRAM, (TOP, END), &[b, a]).unwrap();
    let kept: Vec<_> = map.runs().iter().filter(|r| r.kind != CONVENTIONAL).collect();
    assert_eq!(kept[1], &Run { kind: RESERVED, start: a.0, end: b.0 + b.1 });
    assert_eq!(kept[1].attribute(), 0);
}

#[test]
fn a_window_with_no_whole_page_or_too_many_kept_is_refused() {
    assert!(build(DRAM, (TOP, TOP + 0x800), &[]).is_none());
    assert!(build(DRAM, (END, TOP), &[]).is_none());
    assert!(build((u64::MAX - 0x1000, 0x2000), (0, u64::MAX), &[]).is_none());
    assert!(build(DRAM, (TOP, END), &[STAGE; MAX_KEPT + 1]).is_none());
    let most = build(DRAM, (TOP, END), &[STAGE; MAX_KEPT]).unwrap();
    assert!(most.runs().len() <= MAX_RUNS);
}

#[test]
fn spread_kept_ranges_fill_the_map_and_still_fit() {
    let kept: Vec<Kept> = (0..MAX_KEPT as u64)
        .map(|i| (TOP + 0x10_0000 * (2 * i + 1), 0x1000, LOADER_DATA))
        .collect();
    let map = build((DRAM.0 + 0x800, DRAM.1), (TOP, END), &kept).unwrap();
    assert_eq!(map.runs().len(), MAX_RUNS);
    assert_eq!(free_of(&map).len(), MAX_KEPT + 1);
}
