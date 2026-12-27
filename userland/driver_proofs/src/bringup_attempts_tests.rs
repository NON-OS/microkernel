// NONOS Operating System (AGPL-3.0-or-later)
//! The bring-up budget runs from the end of the first attempt: one that
//! waited the budget out on a slow device is still tried again, and one that
//! fails at once still gives up within the budget.

use std::cell::Cell;

use crate::bringup_attempts::attempts::attempts;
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
        .contains("attempts(attempt, uptime, sleep).inspect_err(|err| say_gave_up(driver, err))"));
}
