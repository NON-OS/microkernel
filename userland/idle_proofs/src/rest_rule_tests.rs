// NONOS Operating System (AGPL-3.0-or-later)
//! The two sums of a put-off tick, over every small case.

use crate::rest_rule::{behind, stretched};

#[test]
fn a_tick_is_put_off_only_when_it_is_still_to_come_and_comes_sooner() {
    for due in 0..12u64 {
        for now in 0..12 {
            for rest in 0..12 {
                let want = (now < due && due < now + rest).then_some(now + rest);
                assert_eq!(stretched(due, now, rest), want, "{due} {now} {rest}");
            }
        }
    }
}

#[test]
fn the_ticks_missed_are_those_of_the_grid_and_the_next_is_on_it() {
    for due in 0..12u64 {
        for now in 0..40 {
            for period in 1..8 {
                let grid = (0..100).map(|n| due + n * period);
                let missed = grid.clone().filter(|t| *t <= now).count() as u64;
                let next = grid.clone().find(|t| *t > now).unwrap();
                assert_eq!(behind(due, now, period), (missed, next), "{due} {now} {period}");
            }
        }
    }
}

#[test]
fn the_edges_of_the_counter_do_not_wrap() {
    assert_eq!(behind(5, 9, 0), (0, 5));
    assert_eq!(behind(u64::MAX - 1, u64::MAX, 7), (1, u64::MAX));
    assert_eq!(stretched(u64::MAX - 1, 3, u64::MAX), Some(u64::MAX));
}
