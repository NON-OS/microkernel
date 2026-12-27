// NONOS Operating System (AGPL-3.0-or-later)
//! W4: the firmware restarts rest 1 s, 10 s and 60 s, then each rest twice the
//! one before up to `REST_MAX_MS`, without end, and are forgiven once the radio
//! ran ten minutes without a failure.

use crate::restarts::{Restarts, FORGIVE_MS, REST_MAX_MS};

/// The rest after each of `n` failures, each failure the moment its restart
/// came due.
fn rests(r: &mut Restarts, n: usize) -> Vec<u64> {
    let mut now = 5_000;
    (0..n)
        .map(|_| {
            let at = r.after_failure(now);
            let rest = at - now;
            now = at;
            rest
        })
        .collect()
}

#[test]
fn restarts_rest_longer_each_time_and_never_run_out() {
    let mut r = Restarts::NEW;
    let rests = rests(&mut r, 300);
    assert_eq!(rests[..5], [1_000, 10_000, 60_000, 120_000, 240_000]);
    assert!(rests[5..].iter().all(|&w| w == REST_MAX_MS), "at most one restart in five minutes");
    assert!(rests.windows(2).all(|w| w[1] >= w[0]), "the rest never shrinks");
    assert_eq!(r.tries(), 255, "counted to 255 and still restarting");
}

#[test]
fn ten_quiet_minutes_start_the_rests_again() {
    let mut r = Restarts::NEW;
    assert_eq!(r.after_failure(5_000), 6_000);
    assert_eq!(r.after_failure(7_000), 17_000);
    assert_eq!(r.after_failure(20_000), 80_000);
    assert_eq!(r.after_failure(90_000), 210_000, "a fourth try after a longer rest");
    assert_eq!(r.tries(), 4);
    assert_eq!(r.after_failure(90_000 + FORGIVE_MS - 1), 90_000 + FORGIVE_MS - 1 + 240_000);
    assert_eq!(r.after_failure(90_000 + 2 * FORGIVE_MS), 91_000 + 2 * FORGIVE_MS, "forgiven");
    assert_eq!(r.tries(), 1);
    let mut late = Restarts::NEW;
    assert_eq!(late.after_failure(u64::MAX - 10), u64::MAX, "the rest saturates");
}
