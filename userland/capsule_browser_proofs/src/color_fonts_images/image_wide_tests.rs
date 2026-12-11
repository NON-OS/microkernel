// NONOS Operating System (AGPL-3.0-or-later)
//! A very wide image in a very wide box (NKA-2026-103): a 4,000,000 by 1
//! BMP shown 3,000,000 pixels wide is stored at most MAX_SCALED_SIDE wide,
//! and while it is decoded the heap holds its natural raster and little
//! more, not a 120 MB row of the sums of the box filter.

use super::store_tests::bmp;
use crate::browser::image::{ingest, note_size, Store};
use crate::peak::peak_of;

const MIB: usize = 1 << 20;

#[test]
fn a_wide_image_in_a_wide_box_is_filtered_within_its_raster() {
    let file = bmp(4_000_000, 1, [9, 8, 7]);
    let mut s = Store::new();
    note_size(&mut s, "w", 3_000_000, 0);
    let peak = peak_of(|| ingest(&mut s, "w", &file));
    let d = s.ready("w").expect("the image is kept");
    assert!(d.w <= 16_384 && d.h == 1, "{}x{}", d.w, d.h);
    assert!(peak < 24 * MIB, "{} MiB held at once", peak / MIB);
}
