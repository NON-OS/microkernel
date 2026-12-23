// NONOS Operating System (AGPL-3.0-or-later)
//! A small pixel cap still holds after rounding a scaled side up, for an
//! image whose sides both scale past one pixel, and an image drawn into a
//! box no larger than its cap is not scaled past it.

use super::plan::target;
use super::plan_vector::box_target;

#[test]
fn rounding_up_never_breaks_a_small_pixel_cap() {
    for cap in [2u64, 3, 5, 10, 17, 99] {
        for nat in [(1000, 1000), (640, 480), (300, 200), (777, 555)] {
            let (w, h) = target(nat, (0, 0), cap);
            assert!(u64::from(w) * u64::from(h) <= cap, "{nat:?} at {cap}: {w}x{h}");
        }
    }
}

#[test]
fn a_box_within_the_cap_is_kept_at_its_size() {
    assert_eq!(box_target((100, 100), (50, 40), 1000), (50, 40));
    assert_eq!(box_target((100, 100), (2000, 1000), 1000), (1000, 500));
}
