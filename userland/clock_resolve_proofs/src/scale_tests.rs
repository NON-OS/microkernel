// NONOS Operating System (AGPL-3.0-or-later)
//! The counter scaled to other units: exact, never standing still over an
//! uptime of months, and 0 at a rate nobody knows.

use crate::scale::scale;

const NANOS: u64 = 1_000_000_000;
const DAY: u64 = 24 * 60 * 60;
/// The M5 (24 MHz), QEMU virt (62.5 MHz), and the 1 GHz Armv8.6 asks for.
const RATES: [u64; 3] = [24_000_000, 62_500_000, 1_000_000_000];

#[test]
fn it_is_the_exact_quotient() {
    for hz in RATES {
        for count in [0, 1, hz - 1, hz, hz + 1, 768 * hz, 769 * hz + 7, 200 * DAY * hz + 11] {
            for to in [NANOS, 1_000_000, 1_000] {
                let exact = u128::from(count) * u128::from(to) / u128::from(hz);
                assert_eq!(u128::from(scale(count, hz, to)), exact, "{count} at {hz} to {to}");
            }
        }
    }
}

#[test]
fn the_clock_still_moves_after_months() {
    for hz in RATES {
        for seconds in [768, 769, DAY, 200 * DAY] {
            let now = scale(seconds * hz, hz, NANOS);
            assert_eq!(now, seconds * NANOS);
            assert!(scale((seconds + 1) * hz, hz, NANOS) > now, "{seconds} s at {hz}");
        }
    }
}

#[test]
fn a_duration_of_days_becomes_ticks_in_full() {
    assert_eq!(scale(3 * DAY * NANOS, NANOS, 24_000_000), 3 * DAY * 24_000_000);
}

#[test]
fn a_rate_nobody_knows_gives_zero_and_a_time_past_the_end_stays_at_it() {
    assert_eq!(scale(5, 0, NANOS), 0);
    assert_eq!(scale(u64::MAX, 1, NANOS), u64::MAX);
}

/// The product of ticks and a billion passed 64 bits here, 768.6 s in, and
/// the time stood still from then on.
#[test]
fn it_moves_on_across_the_old_limit_and_holds_at_the_largest_count() {
    const HZ: u64 = 24_000_000;
    let limit = u64::MAX / NANOS;
    let times = [limit - 24, limit - 1, limit, limit + 1, limit + 24].map(|t| scale(t, HZ, NANOS));
    assert_eq!(times[2] / NANOS, 768);
    assert!(times.windows(2).all(|pair| pair[0] < pair[1]), "{times:?}");
    assert_eq!(times[4] - times[0], 2_000);
    for to in [1_000_000, 1_000] {
        let exact = u128::from(u64::MAX) * u128::from(to) / u128::from(HZ);
        assert_eq!(u128::from(scale(u64::MAX, HZ, to)), exact);
    }
    // 24,000 years of nanoseconds do not fit: held at the end, never back.
    assert_eq!(scale(u64::MAX, HZ, NANOS), u64::MAX);
}
