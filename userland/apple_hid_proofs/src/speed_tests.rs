// NONOS Operating System (AGPL-3.0-or-later)
//! How far the pointer and the wheel go for a stroke on a pad of the size the
//! M5 gives, 12194 by 7408: the same for a unit of the pad on both axes, more
//! for a fast stroke up to a limit, and nothing lost of a slow one.

use crate::model::keyboard::TRACKPAD;
use crate::model::mac::Mac;
use crate::pad_wire::{range, report, tip};

const PAD_AT: u8 = 3;
const WIDE: i16 = 12194;
const HIGH: i16 = 7408;
/// Half a pixel for a unit of 800 on the width: the slowest stroke.
const TENTH_SLOW: i32 = 40;
/// 22 sixteenths: the fastest.
const TENTH_FAST: i32 = 110;

fn up() -> Mac {
    let mut mac = Mac::up();
    mac.describe(PAD_AT, TRACKPAD);
    mac.feature(PAD_AT, &range((0, 0), (WIDE, HIGH)));
    mac.turn();
    mac
}

fn far(events: &[String]) -> (i32, i32) {
    let moves = events.iter().filter_map(|e| e.strip_prefix("move ")?.split_once(','));
    moves.fold((0, 0), |(x, y), (dx, dy)| {
        (x + dx.parse::<i32>().unwrap(), y + dy.parse::<i32>().unwrap())
    })
}

/// One finger moved by (`dx`, `dy`) from the middle, in `n` reports.
fn stroke(dx: i32, dy: i32, n: i32) -> (i32, i32) {
    let mut mac = up();
    let at = |d: i32, i: i32, from: i16| (i32::from(from) + d * i / n) as i16;
    let mut went = (0, 0);
    for i in 0..=n {
        mac.report(PAD_AT, &report(0, &[tip(1, at(dx, i, WIDE / 2), at(dy, i, HIGH / 2))]));
        let (x, y) = far(&mac.turn());
        went = (went.0 + x, went.1 + y);
    }
    went
}

#[test]
fn a_slow_stroke_goes_half_as_far_as_the_width_is_wide_and_loses_nothing() {
    let tenth = i32::from(WIDE) / 10;
    for n in [60, 120, 400] {
        let (x, y) = stroke(tenth, 0, n);
        assert!((TENTH_SLOW - 1..=TENTH_SLOW + 5).contains(&x), "{n} reports: {x}");
        assert_eq!(y, 0);
    }
}

#[test]
fn both_axes_and_both_ways_go_as_far() {
    let tenth = i32::from(WIDE) / 10;
    for n in [5, 20, 120] {
        let (right, _) = stroke(tenth, 0, n);
        assert_eq!(stroke(-tenth, 0, n), (-right, 0), "{n} reports");
        assert_eq!(stroke(0, tenth, n), (0, -right), "{n} reports, away from the user is up");
        assert_eq!(stroke(0, -tenth, n), (0, right), "{n} reports");
    }
}

#[test]
fn a_faster_stroke_goes_no_less_far_and_never_past_the_limit() {
    let tenth = i32::from(WIDE) / 10;
    let went: Vec<i32> = [400, 120, 60, 30, 15, 8, 4].map(|n| stroke(tenth, 0, n).0).to_vec();
    assert!(went.is_sorted(), "{went:?}");
    assert!(went.iter().all(|x| (TENTH_SLOW - 1..=TENTH_FAST).contains(x)), "{went:?}");
    assert!(went[6] * 2 > went[0] * 3, "{went:?}");
}

/// Two fingers moved together toward the user by `d`, in `n` reports.
fn scroll(d: i32, n: i32) -> i32 {
    let mut mac = up();
    let mut wheel = 0;
    for i in 0..=n {
        let y = (i32::from(HIGH) - 400 - d * i / n) as i16;
        mac.report(PAD_AT, &report(0, &[tip(1, 4000, y), tip(2, 7000, y)]));
        let turned = mac.turn();
        assert_eq!(far(&turned), (0, 0), "two fingers move no pointer");
        wheel += turned
            .iter()
            .filter_map(|e| e.strip_prefix("wheel ")?.parse::<i32>().ok())
            .sum::<i32>();
    }
    wheel
}

#[test]
fn a_scroll_goes_by_the_way_alone_however_fast() {
    let notch = i32::from(HIGH) / 32;
    for n in [7, 10, 40, 200] {
        assert_eq!(scroll(10 * notch, n), -10, "{n} reports");
        assert_eq!(scroll(10 * notch - 1, n), -9, "{n} reports, a part of a notch waits");
    }
}
