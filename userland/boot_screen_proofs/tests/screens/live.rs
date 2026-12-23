// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The ledger as the loader drives it: each event draws the screen again and
//! each check that settles is a line on the console, with its time.

use boot_screen_proofs::display::boot::ledger::{live, settle};
use boot_screen_proofs::display::boot::ledger::{IMAGE, MEASURE, PROOF, ROLLBACK, SIGNATURE};
use boot_screen_proofs::display::boot::log_state::State;
use boot_screen_proofs::display::boot::stage::StageStatus::{Failed, Running, Success};
use boot_screen_proofs::display::term::lines::{shown, take};
use boot_screen_proofs::display::tui::setup::Kind;
use boot_screen_proofs::kernel_verify::KernelProof;
use boot_screen_proofs::screen::shoot;
use boot_screen_proofs::setup::facts::Facts;
use boot_screen_proofs::setup::table::Fact;

use crate::alone::alone;
use crate::checks::{boot, nap, pass, squares, start};
use crate::golden::check;
use crate::png::save;

fn has(lines: &[String], parts: &[&str]) -> bool {
    lines.iter().any(|l| parts.iter().all(|p| l.contains(p)))
}

/// The time on the line of the check `label`.
fn ms(lines: &[String], label: &str) -> u64 {
    let line = lines.iter().find(|l| l.contains(label) && l.contains(" ms")).expect("its line");
    let mut words = line.split_whitespace().rev().skip_while(|w| *w != "ms");
    words.nth(1).and_then(|n| n.parse().ok()).expect("its time")
}

#[test]
fn a_square_fills_only_once_its_check_has_passed() {
    alone("live::a_square_fills_only_once_its_check_has_passed", || {
        let shot = shoot(1920, 1080, 64, || {
            start();
            pass(MEASURE);
            live::event(SIGNATURE, Running);
        });
        save("ledger_live_running", &shot);
        assert_eq!(squares(&shot), [true, false, false, false, false]);
        let shot = shoot(1920, 1080, 64, || {
            live::event(SIGNATURE, Success);
            live::redraw();
        });
        assert_eq!(squares(&shot), [true, true, false, false, false]);
        settle();
        assert!(!has(&take(), &["of 5 passed"]), "a verdict before the checks were done");
    });
}

#[test]
fn a_boot_that_passes_every_check_is_verified() {
    alone("live::a_boot_that_passes_every_check_is_verified", || {
        let shot = shoot(1920, 1080, 0, || boot(true));
        assert_eq!(squares(&shot), [true; 5]);
        assert!(has(&take(), &["verified", "5 of 5 passed"]));
    });
}

/// A boot whose proof was checked to the path alone or with its STARK, and a
/// later stage that says the proof is done.
fn proved(proof: KernelProof) -> ([bool; 5], Vec<String>) {
    let shot = shoot(1920, 1080, 0, || {
        start();
        pass(MEASURE);
        pass(SIGNATURE);
        live::event(PROOF, Running);
        live::proved(proof, &[0x5A; 32]);
        live::event(PROOF, Success);
        pass(ROLLBACK);
        pass(IMAGE);
        settle();
    });
    (squares(&shot), take())
}

/// A development loader checks the path to the root and no STARK: the line
/// takes the dash and keeps it.
#[test]
fn a_proof_with_no_stark_checked_is_not_a_pass() {
    alone("live::a_proof_with_no_stark_checked_is_not_a_pass", || {
        let (squares, lines) = proved(KernelProof::PathOnly);
        assert_eq!(squares.iter().filter(|&&s| !s).count(), 1, "{squares:?}");
        assert!(has(&lines, &["PROOF", "not checked", "path only, no STARK"]), "{lines:?}");
        assert!(has(&lines, &["checked", "4 of 5 passed"]), "{lines:?}");
        assert!(!has(&lines, &["verified"]), "{lines:?}");
    });
}

#[test]
fn a_proof_with_its_stark_checked_is_a_pass() {
    alone("live::a_proof_with_its_stark_checked_is_a_pass", || {
        let (squares, lines) = proved(KernelProof::Stark);
        assert_eq!(squares, [true; 5]);
        assert!(has(&lines, &["PROOF", "passed", "5a5a"]), "{lines:?}");
        assert!(has(&lines, &["verified", "5 of 5 passed"]), "{lines:?}");
    });
}

/// The loading screen, kernel setup and the boot log say the same of one
/// boot: the path alone, the path with its STARK, and a proof refused.
#[test]
fn every_screen_gives_the_proof_one_verdict() {
    alone("live::every_screen_gives_the_proof_one_verdict", || {
        let told = [
            (KernelProof::PathOnly, "not checked", "Path only, no STARK", "NOT CHECKED"),
            (KernelProof::Stark, "passed", "Valid", "VERIFIED"),
            (KernelProof::Refused, "REFUSED", "Not valid", "FAILED"),
        ];
        for (proof, loading, setup, log) in told {
            let mut lines = Vec::new();
            shoot(1920, 1080, 0, || {
                start();
                pass(MEASURE);
                pass(SIGNATURE);
                live::event(PROOF, Running);
                live::proved(proof, &[0x5A; 32]);
                let end = if proof == KernelProof::Refused { Failed } else { Success };
                live::event(PROOF, end);
                lines = take();
            });
            assert!(has(&lines, &["PROOF", loading]), "{proof:?}: {lines:?}");
            let other = told.iter().map(|t| t.1).filter(|&w| w != loading);
            for word in other {
                assert!(!has(&lines, &["PROOF", word]), "{proof:?} {word}: {lines:?}");
            }
            let facts = Facts::empty().checked(true, proof);
            let held = proof == KernelProof::Stark;
            assert_eq!(facts.word(Fact::KernelProof), setup.as_bytes());
            assert!(facts.kind(Fact::KernelProof) == Kind::Checked(held), "{proof:?}");
            assert!(facts.kind(Fact::KernelRoot) == Kind::Checked(held), "{proof:?}");
            let unchecked = facts.why(Fact::KernelProof) == b"No STARK checked on this boot";
            assert_eq!(unchecked, proof == KernelProof::PathOnly);
            assert_eq!(State::of(proof).word(), log.as_bytes());
        }
    });
}

/// The kernel follows the verdict at once, however slow the display is.
#[test]
fn the_kernel_starting_is_on_the_display_before_the_verdict_is_told() {
    alone("live::the_kernel_starting_is_on_the_display_before_the_verdict_is_told", || {
        let shot = shoot(1280, 720, 0, || boot(true));
        assert!(has(&take(), &["verified"]));
        assert!(shown() == shot.px, "the display changed after the verdict");
    });
}

#[test]
fn a_check_left_out_is_told_and_not_called_verified() {
    alone("live::a_check_left_out_is_told_and_not_called_verified", || {
        let shot = shoot(1920, 1080, 0, || boot(false));
        save("ledger_live_no_floor", &shot);
        assert_eq!(squares(&shot), [true, true, false, true, true]);
        let lines = take();
        assert!(has(&lines, &["ROLLBACK", "not checked", "14, no TPM floor"]), "{lines:?}");
        assert!(has(&lines, &["checked", "4 of 5 passed"]), "{lines:?}");
        assert!(!has(&lines, &["verified"]), "{lines:?}");
    });
}

#[test]
fn a_refused_check_keeps_its_own_time_and_ends_the_ledger() {
    alone("live::a_refused_check_keeps_its_own_time_and_ends_the_ledger", || {
        shoot(1920, 1080, 0, || {
            start();
            pass(MEASURE);
            live::event(SIGNATURE, Running);
            nap(30);
            live::done(SIGNATURE);
            /* The decision comes later and says again that the check runs. */
            nap(600);
            live::event(SIGNATURE, Running);
            live::event(SIGNATURE, Failed);
            live::event(SIGNATURE, Success);
            pass(PROOF);
            settle();
        });
        let lines = take();
        assert!(has(&lines, &["SIGNATURE", "REFUSED"]), "{lines:?}");
        /* Both on the clock of the ledger, whose rate a busy host skews. */
        let (t, all) = (ms(&lines, "SIGNATURE"), ms(&lines, "1 of 5 passed"));
        assert!(t > 0 && t * 3 < all, "{t} of {all} ms is not the time of the check");
        assert!(has(&lines, &["refused", "1 of 5 passed"]), "{lines:?}");
        assert!(!has(&lines, &["PROOF", "passed"]), "a check passed after the refusal");
    });
}

#[test]
fn a_second_kernel_starts_from_empty_lines() {
    alone("live::a_second_kernel_starts_from_empty_lines", || {
        let shot = shoot(1920, 1080, 0, || {
            start();
            for i in [MEASURE, SIGNATURE, PROOF, IMAGE] {
                pass(i);
            }
            live::event(MEASURE, Running);
        });
        assert_eq!(squares(&shot), [false; 5]);
    });
}

#[test]
fn nothing_is_drawn_or_told_before_the_checks_start() {
    alone("live::nothing_is_drawn_or_told_before_the_checks_start", || {
        let shot = shoot(800, 600, 0, || {
            live::event(ROLLBACK, Success);
            live::redraw();
            settle();
        });
        assert!(shot.px.iter().all(|&p| p == 0x00C0_FFEE), "something was drawn");
        assert!(take().is_empty());
    });
}

/// The stills of the films. Times differ from run to run and are a few
/// pixels, inside what a golden allows.
#[test]
fn a_verified_boot_matches_its_goldens() {
    alone("live::a_verified_boot_matches_its_goldens", || {
        let small = shoot(1920, 1080, 64, || boot(true));
        check("ledger_6_verified", &small);
        check("ledger_6_verified", &shoot(3840, 2160, 64, live::redraw));
    });
}
