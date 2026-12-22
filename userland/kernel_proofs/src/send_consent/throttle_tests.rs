// NONOS Operating System (AGPL-3.0-or-later)
//! The throttle on send consent asks: a capsule that loops ask and a wrong
//! redeem gets at most OPEN_ASKS_PER_BOOT guesses a boot, each later than
//! the doubling wait allows, while a person who approves every ask is
//! never stopped.

use super::rule::Consent;
use super::throttle::{
    wait_after, Refused, Throttle, FIRST_WAIT_MS, LONGEST_WAIT_MS, OPEN_ASKS_PER_BOOT,
};

const DIGEST: [u8; 32] = [7; 32];
const PID: u32 = 11;

/// The kernel ask and redeem (console.rs) over the pure parts, with the
/// clock in the hand of the caller.
fn ask(c: &mut Consent, t: &mut Throttle, now: u64, code: u32) -> Result<(), Refused> {
    t.admit(now)?;
    c.arm(DIGEST, code, PID);
    Ok(())
}

fn redeem(c: &mut Consent, t: &mut Throttle, now: u64, answer: u32) -> bool {
    if !c.is_open_for(PID) {
        return false;
    }
    let ok = c.redeem(DIGEST, answer, PID);
    if ok {
        t.approved();
    } else {
        t.failed(now);
    }
    ok
}

#[test]
fn the_wait_doubles_from_a_second_to_an_hour() {
    assert_eq!(wait_after(0), 0);
    assert_eq!(wait_after(1), FIRST_WAIT_MS);
    for n in 1..200u32 {
        let (a, b) = (wait_after(n), wait_after(n + 1));
        assert!(b >= a && b <= LONGEST_WAIT_MS, "{n}: {a} then {b}");
        if a < LONGEST_WAIT_MS / 2 {
            assert_eq!(b, 2 * a);
        }
    }
    assert_eq!(wait_after(u32::MAX), LONGEST_WAIT_MS);
}

/// The attack: ask, guess wrong, ask again as soon as the throttle allows,
/// a million times. The code is one the loop never guesses, so every
/// guess fails, which is the best case of the attacker for guess count.
#[test]
fn a_loop_of_wrong_guesses_is_capped_and_slowed() {
    let (mut c, mut t) = (Consent::new(), Throttle::new());
    let (mut now, mut guesses, mut refused_spent) = (0u64, 0u32, 0u32);
    for i in 0..1_000_000u32 {
        match ask(&mut c, &mut t, now, 999_999) {
            Ok(()) => {
                assert!(!redeem(&mut c, &mut t, now, i % 999_999));
                guesses += 1;
            }
            Err(Refused::Wait { until_ms }) => {
                assert!(until_ms > now);
                now = until_ms;
            }
            Err(Refused::Spent) => refused_spent += 1,
        }
    }
    assert_eq!(guesses, OPEN_ASKS_PER_BOOT);
    assert!(refused_spent > 0);
    // 4095 s for the twelve doubling waits, then an hour each.
    let floor = 4_095_000 + u64::from(OPEN_ASKS_PER_BOOT - 1 - 12) * LONGEST_WAIT_MS;
    assert_eq!(now, floor);
}

#[test]
fn no_ask_is_armed_before_the_wait_ends() {
    let (mut c, mut t) = (Consent::new(), Throttle::new());
    ask(&mut c, &mut t, 0, 1).unwrap();
    assert!(!redeem(&mut c, &mut t, 10, 2));
    assert_eq!(ask(&mut c, &mut t, 10, 1), Err(Refused::Wait { until_ms: 10 + FIRST_WAIT_MS }));
    assert!(ask(&mut c, &mut t, 10 + FIRST_WAIT_MS - 1, 1).is_err());
    assert!(ask(&mut c, &mut t, 10 + FIRST_WAIT_MS, 1).is_ok());
}

#[test]
fn a_redeem_with_no_ask_open_costs_nothing() {
    let (mut c, mut t) = (Consent::new(), Throttle::new());
    for now in 0..100 {
        assert!(!redeem(&mut c, &mut t, now, 0));
    }
    assert!(ask(&mut c, &mut t, 100, 5).is_ok());
}

#[test]
fn a_person_who_approves_every_ask_is_never_stopped() {
    let (mut c, mut t) = (Consent::new(), Throttle::new());
    for i in 0..10_000u32 {
        let code = i % 1_000_000;
        ask(&mut c, &mut t, u64::from(i), code).unwrap();
        assert!(redeem(&mut c, &mut t, u64::from(i), code));
        assert!(c.take(DIGEST, PID));
    }
}

#[test]
fn an_approval_clears_the_wait_after_a_typo() {
    let (mut c, mut t) = (Consent::new(), Throttle::new());
    ask(&mut c, &mut t, 0, 42).unwrap();
    assert!(!redeem(&mut c, &mut t, 0, 41));
    ask(&mut c, &mut t, FIRST_WAIT_MS, 42).unwrap();
    assert!(redeem(&mut c, &mut t, FIRST_WAIT_MS, 42));
    assert!(ask(&mut c, &mut t, FIRST_WAIT_MS, 43).is_ok());
}
