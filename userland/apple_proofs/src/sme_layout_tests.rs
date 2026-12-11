// NONOS Operating System (AGPL-3.0-or-later)
//! Row A-11: the SME save area. Only the SVLs the architecture allows are
//! taken; at the M5 64 bytes the parts lie where the assembly stores them
//! and fill 6,336 bytes with ZT0; every part starts 16-aligned at every
//! SVL; and only the live parts are moved.

use crate::apple::sme_layout::*;

#[test]
fn only_allowed_vector_lengths() {
    for bad in [0, 8, 24, 48, 512, usize::MAX] {
        assert_eq!(SmeLayout::new(bad, true), None, "{bad}");
    }
    for svl in [16, 32, 64, 128, 256] {
        assert!(SmeLayout::new(svl, false).is_some(), "{svl}");
    }
}

#[test]
fn the_m5_area() {
    let l = SmeLayout::new(64, true).unwrap();
    assert_eq!((l.z(), l.p(), l.za(), l.zt0(), l.size()), (0, 2048, 2176, 6272, 6336));
    assert_eq!(SmeLayout::new(64, false).unwrap().size(), 6272);
}

#[test]
fn every_part_is_aligned_and_inside() {
    for svl in [16, 32, 64, 128, 256] {
        for sme2 in [false, true] {
            let l = SmeLayout::new(svl, sme2).unwrap();
            for at in [l.z(), l.p(), l.za(), l.zt0()] {
                assert_eq!(at % 16, 0, "svl {svl}");
            }
            assert!(l.p() < l.za() && l.za() < l.zt0() && l.zt0() <= l.size());
            assert_eq!(l.size(), 34 * svl + svl * svl + if sme2 { 64 } else { 0 });
        }
    }
}

#[test]
fn only_live_parts_move() {
    let (with, without) = (SmeLayout::new(64, true).unwrap(), SmeLayout::new(64, false).unwrap());
    let p = |z, za, zt0| Parts { z_and_p: z, za, zt0 };
    assert_eq!(parts(0, &with), p(false, false, false));
    assert_eq!(parts(SVCR_SM, &with), p(true, false, false));
    assert_eq!(parts(SVCR_ZA, &with), p(false, true, true));
    assert_eq!(parts(SVCR_ZA, &without), p(false, true, false));
    assert_eq!(parts(!0, &with), p(true, true, true));
}
