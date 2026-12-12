// NONOS std PAL: how long a timed wait of std lasts. thread::sleep and a
// futex wait with a timeout are both measured on the monotonic clock
// (time.rs monotonic_ms), never the wall clock: the kernel refuses the wall
// clock (-ENODATA) unless it has both a TSC rate and a boot epoch
// (src/syscall/microkernel/time/read.rs:41-44), and NTP steps it forward or
// back, so a sleep measured on it could end early, late, or never. Pure over
// the clock it reads and the pause it takes, so userland/std_pal_proofs runs
// it on the host.

/// Pauses until `now` reads `ms` past its first reading. A reading the
/// kernel refuses ends the wait after one pause: no length can be measured
/// on such a clock, a sleep that never ends is a hang, and the one pause
/// still yields the core to a caller that sleeps in a loop.
pub fn pass(ms: u64, mut now: impl FnMut() -> Option<u64>, mut pause: impl FnMut()) {
    let Some(start) = now() else { return pause() };
    while let Some(t) = now() {
        if t.saturating_sub(start) >= ms {
            return;
        }
        pause();
    }
}

/// When a wait of `ms` begun at the reading `now` ends: never sooner than a
/// millisecond on, the grain of the clock. None when the clock refused.
pub fn ends(now: Option<u64>, ms: u64) -> Option<u64> {
    now.map(|t| t.saturating_add(ms.max(1)))
}

/// What is left of a wait that `ends` when the clock reads `now`; None once
/// it has run out, or when either reading was refused, which the caller
/// answers as a timeout rather than wait on a clock it cannot read.
pub fn left(ends: Option<u64>, now: Option<u64>) -> Option<u64> {
    ends?.checked_sub(now?).filter(|&rest| rest > 0)
}

/// A futex wait: while `word` reads `expected`, `block(rest)` waits in the
/// kernel for at most `rest` ms, 0 meaning no deadline. With a timeout of
/// `ms`, a wait that has run out, or whose clock was refused, returns false
/// and never blocks with no deadline. True once `word` reads anything else.
pub fn futex(
    ms: Option<u64>,
    (mut word, expected): (impl FnMut() -> u32, u32),
    mut now: impl FnMut() -> Option<u64>,
    mut block: impl FnMut(u64),
) -> bool {
    let deadline = ms.map(|ms| ends(now(), ms));
    while word() == expected {
        block(match deadline {
            Some(end) => match left(end, now()) {
                Some(rest) => rest,
                None => return false,
            },
            None => 0,
        });
    }
    true
}
