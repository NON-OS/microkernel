// NONOS Operating System (AGPL-3.0-or-later)
//! A machine with no Wi-Fi card and no Bluetooth adapter: the page says so
//! once, and its looks for the hardware are counted here, a page left open
//! with a tick each second, as the Settings app ticks it.

use crate::absent::{wait_ms, Absent, FIRST_MS, MOST_MS};

/// Looks over `secs` seconds of ticks a second apart, the hardware there
/// from `found_at` seconds on (never, if none), and when it was first seen.
fn run(secs: i64, found_at: Option<i64>) -> (u32, Option<i64>) {
    let (mut a, mut looks, mut seen) = (Absent::new(), 0, None);
    for t in 0..secs {
        let now = t * 1000;
        if !a.due(now) {
            continue;
        }
        looks += 1;
        if found_at.is_some_and(|f| t >= f) {
            seen = seen.or(Some(t));
            a.found();
        } else {
            a.missed(now);
        }
    }
    (looks, seen)
}

#[test]
fn ten_minutes_with_nothing_there_are_a_few_dozen_looks_not_six_hundred() {
    let (looks, _) = run(600, None);
    assert!(looks <= 25, "{looks} looks in ten minutes");
    let (hour, _) = run(3600, None);
    assert!(hour <= 125, "{hour} looks in an hour, one each 30 s once settled");
}

#[test]
fn the_wait_doubles_to_half_a_minute_and_stays() {
    assert_eq!(wait_ms(0), FIRST_MS);
    assert_eq!(wait_ms(1), 2000);
    assert_eq!(wait_ms(4), 16_000);
    assert_eq!(wait_ms(5), MOST_MS);
    assert_eq!(wait_ms(u32::MAX), MOST_MS, "never past half a minute, never overflows");
}

#[test]
fn hardware_that_comes_later_is_seen_within_half_a_minute() {
    let (_, seen) = run(600, Some(300));
    let seen = seen.expect("seen");
    assert!((300..=330).contains(&seen), "seen at {seen}s");
}

#[test]
fn hardware_there_is_asked_each_tick_as_before() {
    let (looks, seen) = run(60, Some(0));
    assert_eq!((looks, seen), (60, Some(0)));
}

#[test]
fn opening_the_page_again_looks_at_once() {
    let mut a = Absent::new();
    for t in 0..8 {
        a.missed(t * 60_000);
    }
    assert!(!a.due(7 * 60_000 + 1));
    a.found();
    assert!(a.due(0));
    let src = include_str!("../../capsule_settings/src/settings/state/set_section.rs");
    assert!(src.contains("state.wifi_absent.found();"));
    assert!(src.contains("state.bt_absent.found();"));
}

#[test]
fn both_pages_skip_a_look_not_yet_due_and_count_what_they_found() {
    let src = include_str!("../../capsule_settings/src/settings/page_tick.rs");
    for (page, absent, there) in [
        ("Section::Wifi =>", "state.wifi_absent", "state.wifi.driver.is_some()"),
        ("Section::Bluetooth =>", "state.bt_absent", "!state.bt.nothing_there()"),
    ] {
        let at = &src[src.find(page).expect(page)..];
        let due = at.find(&format!("if !{absent}.due(now)")).expect("skips when not due");
        let seen = at.find(&format!("seen(&mut {absent}, {there}, now)")).expect("counts");
        assert!(due < seen, "{page}");
    }
}
