// NONOS Operating System (AGPL-3.0-or-later)
//! The access point's own codes, worded in place of the join's status.

use crate::ap_words::{ap_text, said_text, NO_ANSWER};
use crate::join_wire::{ConnectResult, AKM_SAE};

// A dropped WPA2 join that sent `sent` frames and got `eapol` handshake
// frames back.
fn dropped(sent: u32, eapol: u32) -> ConnectResult {
    ConnectResult { code: -6, sent, eapol, akm: 2, ..Default::default() }
}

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

#[test]
fn a_wpa2_join_with_no_handshake_frame_back_says_the_access_point_was_silent() {
    assert_eq!(said_text(&dropped(12, 0)), Some(NO_ANSWER));
    assert_eq!(said_text(&ConnectResult { akm: 0, ..dropped(12, 0) }), Some(NO_ANSWER));
}

#[test]
fn a_handshake_that_began_still_points_at_the_passphrase() {
    // The access point sent its first handshake frame, so the passphrase
    // was tried: the status line's "check the passphrase" stands.
    assert_eq!(said_text(&dropped(12, 1)), None);
}

#[test]
fn wpa3_and_a_reply_without_counters_keep_the_status_line() {
    assert_eq!(said_text(&ConnectResult { akm: AKM_SAE, ..dropped(12, 0) }), None);
    assert_eq!(said_text(&dropped(0, 0)), None, "a bare status carries no counters");
}

#[test]
fn the_access_points_reason_comes_before_its_silence() {
    let r = ConnectResult { ap_code: 5, ..dropped(12, 0) };
    assert_eq!(said_text(&r), ap_text(-6, 5));
    for code in [-2, -5, -10] {
        assert_eq!(said_text(&ConnectResult { code, ..dropped(12, 0) }), None, "{code}");
    }
}

#[test]
fn the_silence_line_fits_the_panels_72_bytes() {
    assert!(NO_ANSWER.len() <= 72);
}
