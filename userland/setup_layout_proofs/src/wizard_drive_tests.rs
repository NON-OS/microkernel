// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Verify the setup portion of the keyboard-driven guest checks.

use crate::server::order::{
    DONE, HOST, KEYBOARD, LOCAL_SOFTWARE, LOCK, MODE, NAME, REVIEW, TIME_ZONE,
};
use crate::server::step::{Navigation, Outcome, K_ENTER};
use crate::wizard_lock::{Keyed, LockStep, Stage};

fn verify(script: &str, finish: u8, install: bool) {
    let mut nav = Navigation::default();
    let mut step = KEYBOARD;
    let mut lock = LockStep::new();
    let mut installing = false;
    for line in script.lines() {
        let outcome = match line {
            "key:ret" if step == LOCK => {
                if lock.stage == Stage::New && lock.new.is_empty() && nav.can_defer_lock() {
                    Outcome::DeferLock
                } else {
                    match lock.key(K_ENTER) {
                        Keyed::Advance => Outcome::Advance,
                        Keyed::Back => Outcome::Back,
                        Keyed::Stay => Outcome::Stay,
                    }
                }
            }
            "key:ret" => Outcome::Advance,
            "key:end" if step == MODE => {
                installing = true;
                Outcome::Stay
            }
            line if line.starts_with("type:") => {
                assert!([NAME, HOST, LOCK].contains(&step), "input on screen {step}: {line}");
                if step == LOCK {
                    let typed = line.strip_prefix("type:").unwrap();
                    let typed = if typed == "{secret}" { "test-passphrase" } else { typed };
                    for c in typed.chars() {
                        assert_eq!(lock.key(u32::from(c)), Keyed::Stay);
                    }
                }
                Outcome::Stay
            }
            line if line.starts_with("shot:") => {
                for (suffix, expected) in [
                    ("keyboard", KEYBOARD),
                    ("timezone", TIME_ZONE),
                    ("mode-amnesic", MODE),
                    ("mode-install", MODE),
                    ("software", LOCAL_SOFTWARE),
                    ("software-allowed", LOCAL_SOFTWARE),
                    ("software-was-allowed", LOCAL_SOFTWARE),
                    ("software-only-nonos", LOCAL_SOFTWARE),
                    ("software-found", LOCAL_SOFTWARE),
                    ("review", REVIEW),
                ] {
                    if line.ends_with(suffix) {
                        assert_eq!(step, expected, "{line}");
                    }
                }
                Outcome::Stay
            }
            _ => Outcome::Stay,
        };
        step = nav.apply(step, outcome, installing);
        if step == DONE {
            break;
        }
    }
    assert_eq!(step, finish);
    assert_eq!(installing, install);
}

#[test]
fn zero_state_checks_drive_the_expected_screens() {
    verify(include_str!("../../../tools/nonos_zero_state/steps/setup.steps"), DONE, false);
    verify(include_str!("../../../tools/nonos_zero_state/steps/consent-a.steps"), DONE, true);
    verify(include_str!("../../../tools/nonos_zero_state/steps/consent-b.steps"), DONE, false);
    verify(
        include_str!("../../../tools/nonos_zero_state/steps/consent-c.steps"),
        LOCAL_SOFTWARE,
        false,
    );
}

#[test]
fn runtime_checks_reach_the_desktop_after_setup() {
    for script in [
        include_str!("../../nonos_musl/test/libc-test.steps"),
        include_str!("../../nonos_cpython/test/cpython-smoke.steps"),
        include_str!("../../nonos_cpython/test/loopback-rate.steps"),
        include_str!("../../nonos_cpython/test/regrtest.steps"),
    ] {
        verify(script, DONE, false);
    }
}
