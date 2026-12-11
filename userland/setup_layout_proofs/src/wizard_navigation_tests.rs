// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! First-boot phase order and review edit navigation.

use super::order::{
    phase, progress, review_target, APPEARANCE, DONE, HOST, KEYBOARD, LOCAL_SOFTWARE, LOCK, MODE,
    NAME, NETWORK, PHASE_NAMES, PRIVACY, QWEN, REVIEW, TIME_ZONE,
};
use super::step::{review_key, Navigation, Outcome, K_ENTER};

#[test]
fn the_fourteen_screens_cover_six_phases_in_order() {
    assert_eq!(PHASE_NAMES.len(), 6);
    let groups = [0, 0, 1, 1, 1, 2, 2, 2, 3, 4, 4, 4, 4, 5];
    assert_eq!((0..DONE).map(phase).collect::<Vec<_>>(), groups);
    let mut nav = Navigation::default();
    for step in KEYBOARD..DONE {
        assert_eq!(nav.apply(step, Outcome::Advance, false), step + 1);
    }
}

#[test]
fn progress_advances_on_each_screen_and_stops_at_the_end() {
    let width = 140;
    for step in KEYBOARD..DONE {
        assert_eq!(progress(step, width), 10 * u32::from(step + 1));
    }
    assert_eq!(progress(u8::MAX, u32::MAX), u32::MAX);
}

#[test]
fn each_review_digit_round_trips_to_review() {
    use crate::wizard_render::linear_footer;
    let expected =
        [KEYBOARD, NAME, HOST, TIME_ZONE, NETWORK, APPEARANCE, QWEN, MODE, LOCAL_SOFTWARE];
    let mut nav = Navigation::default();
    nav.apply(LOCK, Outcome::Advance, false);
    assert!(matches!(review_key(K_ENTER), Outcome::Advance));
    for (key, step) in (b'1'..=b'9').zip(expected) {
        let key = u32::from(key);
        assert_eq!(review_target(key), Some(step));
        assert_eq!(nav.apply(REVIEW, review_key(key), false), step);
        assert!(nav.editing());
        if step == TIME_ZONE {
            assert_eq!(linear_footer(nav.editing()), b"ENTER OR ESC REVIEW");
        }
        assert_eq!(nav.apply(step, Outcome::Stay, false), step);
        assert_eq!(nav.apply(step, Outcome::Advance, false), REVIEW);
        assert!(!nav.editing());
    }
    assert_eq!(linear_footer(nav.editing()), b"ENTER NEXT  ESC BACK");
    assert_eq!(nav.apply(REVIEW, review_key(u32::from(b'4')), false), TIME_ZONE);
    assert_eq!(nav.apply(TIME_ZONE, Outcome::Back, false), REVIEW);
    assert_eq!(nav.apply(REVIEW, Outcome::Edit(u32::from(b'0')), false), REVIEW);
    assert_eq!(nav.apply(LOCAL_SOFTWARE, Outcome::Edit(u32::from(b'1')), false), LOCAL_SOFTWARE);
}

#[test]
fn back_leaves_an_edit_without_finishing_setup() {
    let mut nav = Navigation::default();
    assert_eq!(nav.apply(REVIEW, Outcome::Edit(u32::from(b'5')), false), NETWORK);
    assert_eq!(nav.apply(NETWORK, Outcome::Back, false), REVIEW);
    assert_eq!(nav.apply(REVIEW, Outcome::Back, false), LOCAL_SOFTWARE);
    assert_eq!(nav.apply(REVIEW, Outcome::Advance, false), DONE);
}

#[test]
fn install_skips_lock_in_both_directions() {
    let mut nav = Navigation::default();
    assert_eq!(nav.apply(HOST, Outcome::Advance, true), MODE);
    assert_eq!(nav.apply(MODE, Outcome::Back, true), HOST);
    assert_eq!(nav.apply(MODE, Outcome::Advance, true), NETWORK);
}

#[test]
fn changing_from_install_to_desktop_requires_a_lock_choice() {
    let mut nav = Navigation::default();
    assert_eq!(nav.apply(MODE, Outcome::Advance, false), LOCK);
    assert_eq!(nav.apply(LOCK, Outcome::Back, false), MODE);
    assert_eq!(nav.apply(MODE, Outcome::Advance, false), LOCK);
    assert_eq!(nav.apply(LOCK, Outcome::Advance, false), NETWORK);
    assert_eq!(nav.apply(MODE, Outcome::Advance, true), NETWORK);
    assert_eq!(nav.apply(MODE, Outcome::Advance, false), LOCK);

    let mut nav = Navigation::default();
    assert_eq!(nav.apply(REVIEW, Outcome::Edit(u32::from(b'8')), true), MODE);
    assert_eq!(nav.apply(MODE, Outcome::Advance, false), LOCK);
    assert_eq!(nav.apply(LOCK, Outcome::Advance, false), REVIEW);
}

#[test]
fn privacy_stays_between_the_network_and_desktop_phases() {
    assert_eq!(phase(PRIVACY), 3);
    assert_eq!(phase(APPEARANCE), 4);
}

#[test]
fn the_early_lock_can_wait_for_mode_but_the_desktop_lock_cannot() {
    let mut nav = Navigation::default();
    assert!(nav.can_defer_lock());
    assert_eq!(nav.apply(LOCK, Outcome::DeferLock, false), MODE);
    assert_eq!(nav.apply(MODE, Outcome::Advance, false), LOCK);
    assert!(!nav.can_defer_lock());
    assert_eq!(nav.apply(LOCK, Outcome::DeferLock, false), LOCK);
    assert_eq!(nav.apply(LOCK, Outcome::Advance, false), NETWORK);

    let mut nav = Navigation::default();
    assert_eq!(nav.apply(LOCK, Outcome::DeferLock, false), MODE);
    assert_eq!(nav.apply(MODE, Outcome::Advance, true), NETWORK);
}

#[test]
fn an_earlier_review_edit_cannot_reopen_software_consent_restore() {
    let mut nav = Navigation::default();
    assert!(nav.may_restore_software());
    assert_eq!(nav.apply(LOCAL_SOFTWARE - 1, Outcome::Advance, false), LOCAL_SOFTWARE);
    assert!(!nav.may_restore_software());
    assert_eq!(nav.apply(LOCAL_SOFTWARE, Outcome::Advance, false), REVIEW);
    assert_eq!(nav.apply(REVIEW, review_key(u32::from(b'1')), false), KEYBOARD);
    assert!(!nav.may_restore_software());
}
