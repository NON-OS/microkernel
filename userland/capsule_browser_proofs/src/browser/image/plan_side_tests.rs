// NONOS Operating System (AGPL-3.0-or-later)
//! The scaled size of an image (NKA-2026-103), over natural sizes from 1
//! to 4,000,000 on a side and hints up to 100,000 times wider: a scaled
//! side is at most MAX_SCALED_SIDE, the pixels at most the cap, and an
//! image kept at natural size is not scaled at all.

use super::plan::{target, MAX_RASTER_PX, MAX_SCALED_SIDE};

#[test]
fn a_scaled_side_never_passes_the_cap() {
    let sides = [1u32, 2, 3, 100, 1_000, 16_383, 16_384, 16_385, 20_000, 100_000, 1_000_000, 4_000_000];
    for &w in &sides {
        for &h in &sides {
            if u64::from(w) * u64::from(h) > 4_000_000 {
                continue;
            }
            for hint in [(0, 0), (1, 0), (0, 1), (300, 200), (w, 0), (0, h), (w / 2, h / 2), (3_000_000, 1), (100_000, 100_000)] {
                let (tw, th) = target((w, h), hint, MAX_RASTER_PX);
                assert!(u64::from(tw) * u64::from(th) <= MAX_RASTER_PX, "{w}x{h} {hint:?}");
                assert!(tw <= w.max(1) && th <= h.max(1), "{w}x{h} {hint:?}: never above natural");
                if (tw, th) != (w, h) {
                    assert!(tw <= MAX_SCALED_SIDE && th <= MAX_SCALED_SIDE, "{w}x{h} {hint:?} -> {tw}x{th}");
                }
            }
        }
    }
}

#[test]
fn the_audit_target_is_held_to_the_side_cap() {
    let (tw, th) = target((4_000_000, 1), (3_000_000, 0), MAX_RASTER_PX);
    assert_eq!((tw, th), (MAX_SCALED_SIDE, 1));
}
