// NONOS Operating System (AGPL-3.0-or-later)
//! A sleep and a timed futex wait of std end by the monotonic clock: on
//! time, never early when a clock steps back, and never hang on a clock the
//! kernel refuses. Both waits once read the wall clock, which the kernel
//! refuses unless it has both a TSC rate and a boot epoch, and NTP steps.

use crate::waits::{ends, futex, left, pass};
use std::cell::Cell;

/// A sleep of `ms` over a clock that gives `reads` in turn, then holds the
/// last: how many pauses it took. One still pausing after a thousand has
/// hung, and fails the test.
fn slept(ms: u64, reads: &[Option<u64>]) -> usize {
    let (at, pauses) = (Cell::new(0), Cell::new(0));
    let now = || {
        let read = reads[at.get().min(reads.len() - 1)];
        at.set(at.get() + 1);
        read
    };
    pass(ms, now, || {
        pauses.set(pauses.get() + 1);
        assert!(pauses.get() < 1000, "the sleep never ended");
    });
    pauses.get()
}

#[test]
fn a_sleep_ends_once_the_clock_has_moved_its_length() {
    let reads = [Some(10), Some(10), Some(30), Some(59), Some(60)];
    assert_eq!(slept(50, &reads), 3);
    assert_eq!(slept(0, &[Some(7)]), 0, "a zero sleep takes no pause");
}

#[test]
fn a_clock_the_kernel_refuses_ends_the_sleep_instead_of_hanging() {
    // One pause, so a caller that sleeps in a loop still yields the core.
    assert_eq!(slept(250, &[None]), 1);
    assert_eq!(slept(250, &[None, Some(5)]), 1, "a refused first reading is no start");
    // Refused part way: the sleep stops there rather than wait on it.
    assert_eq!(slept(250, &[Some(5), Some(6), None]), 1);
}

#[test]
fn a_clock_read_as_behind_its_start_does_not_end_the_sleep_early() {
    let reads = [Some(1_000), Some(400), Some(900), Some(1_100), Some(1_250)];
    assert_eq!(slept(250, &reads), 3);
}

#[test]
fn a_timed_futex_wait_runs_out_at_its_end_and_on_a_refused_clock() {
    assert_eq!(ends(Some(100), 0), Some(101), "never sooner than one millisecond on");
    assert_eq!(ends(Some(u64::MAX - 1), 9), Some(u64::MAX));
    assert_eq!(ends(None, 9), None);
    assert_eq!(left(Some(150), Some(100)), Some(50));
    assert_eq!(left(Some(150), Some(149)), Some(1), "the last millisecond is waited");
    assert_eq!(left(Some(150), Some(150)), None);
    assert_eq!(left(Some(150), Some(200)), None);
    assert_eq!(left(None, Some(100)), None);
    assert_eq!(left(Some(150), None), None);
}

/// A futex wait of `ms` over a word that holds for `held` checks and a
/// clock that gives `reads` in turn, then holds the last: what it returned,
/// and each `rest` it blocked for. A thousand blocks is a hang.
fn waited(ms: Option<u64>, held: usize, reads: &[Option<u64>]) -> (bool, Vec<u64>) {
    let (at, checks, blocks) = (Cell::new(0), Cell::new(0), std::cell::RefCell::new(Vec::new()));
    let now = || {
        let read = reads[at.get().min(reads.len() - 1)];
        at.set(at.get() + 1);
        read
    };
    // The word holds 7 for `held` reads, then a waker moves it to 8.
    let word = || {
        checks.set(checks.get() + 1);
        7 + u32::from(checks.get() > held)
    };
    let woke = futex(ms, (word, 7), now, |rest| {
        blocks.borrow_mut().push(rest);
        assert!(blocks.borrow().len() < 1000, "the futex wait never ended");
    });
    (woke, blocks.into_inner())
}

#[test]
fn a_futex_wait_blocks_for_what_is_left_and_times_out_at_its_end() {
    let reads = [Some(100), Some(100), Some(130), Some(150)];
    assert_eq!(waited(Some(50), 9, &reads), (false, vec![50, 20]));
    assert_eq!(waited(Some(50), 1, &[Some(100)]), (true, vec![50]), "a wake ends it");
    assert_eq!(waited(Some(50), 0, &[Some(100)]), (true, vec![]), "a word already moved");
    assert_eq!(waited(None, 2, &[None]), (true, vec![0, 0]), "no timeout: no deadline");
}

#[test]
fn a_timed_futex_wait_on_a_refused_clock_times_out_and_never_blocks_unbounded() {
    assert_eq!(waited(Some(50), 9, &[None]), (false, vec![]), "refused at the start");
    assert_eq!(waited(Some(50), 9, &[Some(100), Some(110), None]), (false, vec![40]));
}

/// The PAL files that wait: each reads the monotonic clock and none the wall.
#[test]
fn the_waits_of_std_read_the_monotonic_clock() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../toolchain/nonos-std/sys/");
    for (file, uses) in
        [("thread/nonos.rs", "waits::pass("), ("pal/nonos/futex.rs", "waits::futex(")]
    {
        let text = std::fs::read_to_string(format!("{root}{file}")).expect("a PAL file");
        assert!(!text.contains("MTMS"), "{file} reads the wall clock");
        assert!(text.contains(uses) && text.contains("monotonic_ms"), "{file}");
    }
}
