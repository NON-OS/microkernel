// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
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

//! An embedded controller that stopped answering, in plain words
//! (ec/off_words.rs), held against the health it reads: a stall says it is
//! asked again exactly while a trial is left, and every way it ends says
//! what stops and that it lasts until the next boot; a transaction or an
//! evaluation that ran out of time says the time it had.

#[path = "../../capsule_acpi/src/ec/off_words.rs"]
mod off_words;

use nonos_aml::ec::TRANSACTION_MS;
use nonos_aml::ec::{EcError, Health, Off, BUDGET, FIRST_BACKOFF_MS, STRIKES, TRIALS};
use nonos_aml::exec::ExecLimits;
use off_words::{off_words, ASKED_AGAIN, EVAL_STOPPED, READ_STOPPED, TIMED_OUT};

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

fn timeout(h: &mut Health) -> bool {
    h.note::<()>(&Err(EcError::Timeout))
}

fn plain(line: &str) {
    assert!(line.starts_with("The embedded controller "), "{line}");
    for word in ["EC ", "GPE", "strike", "budget", "storm", "SCI"] {
        assert!(!line.contains(word), "{line}: {word}");
    }
    assert!(line.contains("battery, charger, lid and temperature"), "{line}");
}

#[test]
fn an_ec_that_is_on_says_nothing() {
    let mut h = Health::default();
    assert_eq!(off_words(&h), None);
    for _ in 1..STRIKES {
        timeout(&mut h);
    }
    assert_eq!(off_words(&h), None, "strikes short of a stall");
}

#[test]
fn a_stall_says_it_is_asked_again_while_a_trial_is_left() {
    let (mut h, mut now, mut lines) = (Health::default(), 0, Vec::new());
    while !timeout(&mut h) {}
    loop {
        let line = text(off_words(&h).unwrap()).to_owned();
        plain(&line);
        lines.push(line.clone());
        if h.trials() == TRIALS {
            assert!(line.contains("until the next boot"), "{line}");
            assert!(!line.contains("asked again"), "{line}");
            break;
        }
        assert!(line.contains("asked again"), "trial {}: {line}", h.trials());
        assert!(!line.contains("next boot"), "{line}");
        assert!(!h.retry(now), "the back-off starts when the stall is seen");
        now += FIRST_BACKOFF_MS << TRIALS;
        assert!(h.retry(now), "a trial follows the words that promise it");
        assert!(timeout(&mut h), "one timeout on trial turns it off again");
    }
    assert!(!h.retry(now));
    assert!(!h.retry(now + (FIRST_BACKOFF_MS << TRIALS)), "no trial after words that say none");
    assert_eq!(lines.len(), usize::from(TRIALS) + 1);
}

#[test]
fn a_flood_and_a_spent_budget_last_until_the_next_boot() {
    let mut flood = Health::default();
    assert!(flood.flooded());
    let mut spent = Health::default();
    for _ in 0..BUDGET {
        timeout(&mut spent);
        spent.note(&Ok(()));
    }
    assert_eq!((flood.off, spent.off), (Some(Off::Flooded), Some(Off::Spent)));
    let (f, s) = (text(off_words(&flood).unwrap()), text(off_words(&spent).unwrap()));
    for line in [f, s] {
        plain(line);
        assert!(line.contains("until the next boot") && !line.contains("asked again"), "{line}");
        assert!(!flood.retry(u64::MAX) && !spent.retry(u64::MAX), "{line}: and none is tried");
    }
    assert_ne!(f, s);
}

#[test]
fn being_asked_again_is_said_plainly() {
    let line = text(ASKED_AGAIN);
    assert!(line.starts_with("The embedded controller "), "{line}");
    assert!(!line.contains("EC ") && !line.contains("trial"), "{line}");
}

#[test]
fn a_timeout_says_the_time_it_had() {
    assert_eq!(TRANSACTION_MS, 500, "the words say half a second");
    assert_eq!(ExecLimits::DEFAULT.time_ms, 10_000, "the words say ten seconds");
    assert_eq!(ExecLimits::STATUS.time_ms, 1_500, "the words say a second and a half");
    let (t, e, r) = (text(TIMED_OUT), text(EVAL_STOPPED), text(READ_STOPPED));
    assert!(t.contains("within half a second"), "{t}");
    assert!(e.contains("ten seconds") && e.contains("stopped"), "{e}");
    assert!(r.contains("its second and a half") && r.contains("stopped"), "{r}");
    assert!(!r.contains("ten seconds"), "{r}");
    for line in [t, e, r] {
        assert!(line.starts_with("The "), "{line}");
        assert!(line.contains("embedded controller") && line.contains("not known this time"));
        for word in ["EC ", "GPE", "budget", "AML", "fault"] {
            assert!(!line.contains(word), "{line}: {word}");
        }
    }
}

/// The line said is the one for the budget the method ran under, so a
/// battery or temperature reading stopped at a second and a half is not
/// said to have had ten seconds.
#[test]
fn a_stopped_reading_is_said_with_the_budget_it_ran_under() {
    let eval = include_str!("../../capsule_acpi/src/boot/eval.rs");
    let pick = "let limits = aml.ns.get(id).map_or(ExecLimits::DEFAULT, |e| ExecLimits::for_method(e.seg));";
    let short = "let short = limits == ExecLimits::STATUS;";
    let said =
        "Line::new(if short { crate::ec::READ_STOPPED } else { crate::ec::EVAL_STOPPED }).end();";
    let at = |l: &str| eval.lines().position(|x| x.trim() == l).unwrap_or_else(|| panic!("{l}"));
    assert!(at(pick) < at(short) && at(short) < at(said));
    for seg in [*b"_BST", *b"_BIX", *b"_BIF", *b"_PSR", *b"_TMP", *b"_STA"] {
        assert_eq!(ExecLimits::for_method(seg), ExecLimits::STATUS, "{seg:?}");
    }
}

#[test]
fn a_pass_that_met_more_events_says_so_with_the_bound_it_holds() {
    let w = core::str::from_utf8(off_words::BEHIND).unwrap();
    let bound = format!("({})", nonos_aml::ec::MAX_QUERIES);
    assert!(w.starts_with("The embedded controller had more events waiting"), "{w}");
    assert!(w.contains(&bound) && w.ends_with("none left behind") && w.len() < 256, "{w}");
}

#[test]
fn an_ec_event_with_no_code_or_whose_code_failed_says_so_in_words() {
    let none =
        format!("{}0x51{}", text_of(off_words::NO_METHOD.0), text_of(off_words::NO_METHOD.1));
    assert_eq!(
        none,
        "The embedded controller reported an event (0x51) the firmware gives no code for; it is \
         passed over"
    );
    let failed = format!("{}0x51{}", text_of(off_words::FAULTED.0), text_of(off_words::FAULTED.1));
    assert!(
        failed.starts_with("The firmware's code for an embedded controller event (0x51) failed")
    );
    assert!(failed.ends_with("what it was to report this time is not known") && failed.len() < 256);
}

fn text_of(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}
