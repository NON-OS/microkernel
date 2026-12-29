// NONOS Operating System (AGPL-3.0-or-later)
//! The bring-up budget runs from the end of the first attempt: one that
//! waited the budget out on a slow device is still tried again, and one that
//! fails at once still gives up within the budget.

use std::cell::Cell;

use crate::bringup_attempts::attempts::{attempts, attempts_until};
use crate::bringup_attempts::deadline::BRINGUP_BUDGET_MS;

/// Run `attempts` on a model clock: each attempt takes `took(n)` ms and
/// succeeds when `up(n)`; gives the result, the tries and the time spent.
fn drive(
    took: impl Fn(u32) -> u64,
    up: impl Fn(u32) -> bool,
) -> (Result<u32, &'static str>, u32, u64) {
    let (now, tries) = (Cell::new(0u64), Cell::new(0u32));
    let attempt = || {
        let n = tries.get() + 1;
        tries.set(n);
        now.set(now.get() + took(n));
        if up(n) {
            Ok(n)
        } else {
            Err("not yet")
        }
    };
    let r = attempts(attempt, || now.get(), |ms| now.set(now.get() + ms));
    (r, tries.get(), now.get())
}

#[test]
fn a_first_attempt_that_spent_the_budget_is_tried_again() {
    let (r, tries, _) = drive(|n| if n == 1 { 31_000 } else { 50 }, |n| n == 2);
    assert_eq!(r, Ok(2), "the second attempt finds the disk up");
    assert_eq!(tries, 2);
}

#[test]
fn a_device_that_never_comes_up_is_given_up_a_budget_after_the_first_try() {
    let (r, tries, spent) = drive(|n| if n == 1 { 31_000 } else { 0 }, |_| false);
    assert_eq!(r, Err("not yet"));
    assert!(tries > 2, "{tries}");
    assert_eq!(spent, 31_000 + BRINGUP_BUDGET_MS, "the budget, from the first try's end");
}

#[test]
fn an_attempt_that_fails_at_once_gives_up_within_the_budget() {
    let (r, _, spent) = drive(|_| 0, |_| false);
    assert_eq!(r, Err("not yet"));
    assert_eq!(spent, BRINGUP_BUDGET_MS);
}

#[test]
fn the_capsule_loop_is_these_tries() {
    let run = include_str!("../../libc/src/bringup/run.rs");
    assert!(run
        .contains("attempts_until(attempt, settled, uptime, sleep).inspect_err(|err| say_gave_up(driver, err))"));
    assert!(
        run.contains("bring_up_until(driver, attempt, |_| false)"),
        "bring_up settles on nothing"
    );
    let start = include_str!("../../libc/src/bringup/start.rs");
    assert!(start.contains("start_driver_until(driver, found, attempt, |_| false)"));
    assert!(start.contains("bring_up_until(driver, || attempt(&device), settled)"));
}

/// `attempts_until` on the same model clock: attempt `n` fails with
/// `why(n)`, `settled` judges it; the result, the tries and the time spent.
fn drive_until(
    why: impl Fn(u32) -> &'static str,
    settled: impl Fn(&'static str) -> bool,
) -> (Result<u32, &'static str>, u32, u64) {
    let (now, tries) = (Cell::new(0u64), Cell::new(0u32));
    let attempt = || {
        let n = tries.get() + 1;
        tries.set(n);
        now.set(now.get() + 700);
        Err(why(n))
    };
    let r = attempts_until(attempt, settled, || now.get(), |ms| now.set(now.get() + ms));
    (r, tries.get(), now.get())
}

#[test]
fn a_whole_answer_ends_the_tries_at_once() {
    let (r, tries, spent) = drive_until(|_| "empty", |w| w == "empty");
    assert_eq!(r, Err("empty"));
    assert_eq!((tries, spent), (1, 700), "one walk, no sleep after it");
}

#[test]
fn a_failure_that_is_no_whole_answer_keeps_the_budget() {
    let (r, tries, spent) = drive_until(|_| "busy", |w| w == "empty");
    assert_eq!(r, Err("busy"));
    assert!(tries > 2, "{tries}");
    let budget = 700 + BRINGUP_BUDGET_MS;
    assert!(spent >= budget && spent <= budget + 700, "tried to the budget's end: {spent}");
}

#[test]
fn a_whole_answer_after_a_port_came_up_late_ends_there() {
    let (r, tries, _) = drive_until(|n| if n < 3 { "busy" } else { "empty" }, |w| w == "empty");
    assert_eq!((r, tries), (Err("empty"), 3));
}
