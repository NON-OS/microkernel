// NONOS Operating System (AGPL-3.0-or-later)
//! The access point's own codes, worded in place of the join's status.

use crate::ap_words::ap_text;

#[test]
fn a_full_access_point_says_so_whether_it_refused_or_dropped() {
    let full = Some("The access point is full; try again when a device leaves");
    assert_eq!(ap_text(-5, 17), full);
    assert_eq!(ap_text(-6, 5), full);
}

#[test]
fn a_handshake_dropped_for_its_integrity_check_points_at_the_passphrase() {
    for reason in [14, 15] {
        assert_eq!(ap_text(-6, reason), Some("The handshake failed; check the passphrase"));
    }
}

#[test]
fn no_code_or_an_unworded_one_leaves_the_status_line() {
    assert_eq!(ap_text(-5, 0), None);
    assert_eq!(ap_text(-5, 1), None);
    assert_eq!(ap_text(-6, 0), None);
    assert_eq!(ap_text(-6, 999), None);
}

#[test]
fn only_a_refusal_or_a_drop_reads_the_access_points_code() {
    for code in [0, -1, -2, -3, -7, -8, -9, -10, -11, -12, -13, -14] {
        for ap in [5u16, 12, 15, 17] {
            assert_eq!(ap_text(code, ap), None, "code {code} ap {ap}");
        }
    }
}

#[test]
fn every_line_fits_the_panels_72_bytes() {
    for code in [-5, -6] {
        for ap in 0..=u16::MAX {
            if let Some(t) = ap_text(code, ap) {
                assert!(t.len() <= 72, "{code}/{ap}: {} bytes", t.len());
            }
        }
    }
}
