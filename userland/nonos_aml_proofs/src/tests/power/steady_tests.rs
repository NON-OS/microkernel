// NONOS Operating System (AGPL-3.0-or-later)
//! The time left on the bar only once the rate held (capsule_acpi
//! power/steady.rs): the rate of the one battery moving held within ten
//! percent of its first reading for two minutes gives the time; until
//! then the word says it is being worked out, and the bar says
//! "Calculating"; a rate that strays, turns or is gone starts the wait
//! again; with no rate the bar gives the percent alone. The words are the
//! bar's own (capsule_desktop_shell battery_text), from the word sent.

use super::battery_text::{bar_label, battery_spoken, Ac, Battery, TimeLeft};
use super::battery_text::{LABEL_MAX, SPOKEN_MAX};
use super::steady::{hold, Steady, STEADY_MS, WITHIN};
use super::word::{CALCULATING, DISCHARGING, MINUTES_KNOWN, MINUTES_SHIFT};

const MIN: u64 = 60_000;

/// 57% on its battery, 100 minutes left as the numbers say.
const WORD: u64 = 57 | 1 << 8 | DISCHARGING | 1 << 12 | MINUTES_KNOWN | 100 << MINUTES_SHIFT;

fn bar(w: u64) -> String {
    let rc = w as i64;
    let mut buf = [0u8; LABEL_MAX];
    let n =
        bar_label(Battery::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc), &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn said(w: u64) -> String {
    let rc = w as i64;
    let mut buf = [0u8; SPOKEN_MAX];
    let n = battery_spoken(
        Battery::from_state(rc),
        Ac::from_state(rc),
        TimeLeft::from_state(rc),
        &mut buf,
    );
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

/// The readings a minute apart, each its rate, and whether the time was
/// given after each.
fn run(rates: &[Option<u32>]) -> Vec<bool> {
    let mut s = Steady::default();
    rates
        .iter()
        .enumerate()
        .map(|(i, r)| {
            s.seen(r.map(|r| (false, r)), i as u64 * MIN);
            s.held
        })
        .collect()
}

#[test]
fn the_time_comes_once_the_rate_held_two_minutes() {
    assert_eq!(STEADY_MS, 2 * MIN);
    assert_eq!(run(&[Some(1500); 4]), [false, false, true, true]);
    let mut s = Steady::default();
    s.seen(Some((false, 1500)), 0);
    s.seen(Some((false, 1500)), STEADY_MS - 1);
    assert!(!s.held, "a millisecond short");
    s.seen(Some((false, 1500)), STEADY_MS);
    assert!(s.held);
}

#[test]
fn a_rate_that_strays_turns_or_is_gone_starts_the_wait_again() {
    let edge = 1500 + 1500 * WITHIN as u32 / 100;
    let near = [Some(1500), Some(edge), Some(1500 - 150), Some(1500)];
    assert_eq!(run(&near), [false, false, true, true], "within ten percent holds");
    let far = [Some(1500), Some(1500), Some(edge + 1), Some(edge + 1), Some(edge + 1)];
    assert_eq!(run(&far), [false, false, false, false, true], "past it waits again");
    let gone = [Some(1500), Some(1500), None, Some(1500), Some(1500), Some(1500)];
    assert_eq!(run(&gone), [false, false, false, false, false, true]);
    let mut s = Steady::default();
    for t in 0..3 {
        s.seen(Some((false, 1500)), t * MIN);
    }
    assert!(s.held);
    s.seen(Some((true, 1500)), 3 * MIN);
    assert!(!s.held, "the charger in: the way turned");
}

#[test]
fn the_bar_says_calculating_until_then_and_the_time_after() {
    let first = hold(WORD, false);
    assert_eq!(first & MINUTES_KNOWN, 0);
    assert_eq!(first & CALCULATING, CALCULATING);
    assert_eq!(bar(first), "57% Calculating");
    assert_eq!(said(first), "Battery 57%, calculating the time left");
    assert_eq!(hold(WORD, true), WORD);
    assert_eq!(bar(hold(WORD, true)), "57% 1 h 40 min left");
    assert_eq!(said(hold(WORD, true)), "Battery 57%, about 1 hour 40 minutes left");
}

#[test]
fn with_no_rate_the_bar_gives_the_percent_alone() {
    let no_rate = WORD & !(MINUTES_KNOWN | 0xFFFF << MINUTES_SHIFT);
    for held in [false, true] {
        assert_eq!(hold(no_rate, held), no_rate, "nothing to hold back");
        assert_eq!(bar(hold(no_rate, held)), "57%");
    }
    assert_eq!(said(no_rate), "Battery 57%, time left unknown");
}

#[test]
fn every_short_time_fits_the_bar() {
    for m in [3, 45, 60, 70, 600, 23 * 60 + 50] {
        let w = (WORD & !(0xFFFF << MINUTES_SHIFT)) | (m << MINUTES_SHIFT);
        let s = bar(w);
        assert!(s.ends_with(" left") && s.len() <= LABEL_MAX, "{s}");
    }
    let past_a_day = (WORD & !(0xFFFF << MINUTES_SHIFT)) | (24 * 60) << MINUTES_SHIFT;
    assert_eq!(bar(past_a_day), "57%", "a day or more is no time a rate supports");
}

const REPORT: &str = include_str!("../../../../capsule_acpi/src/power/report.rs");

#[test]
fn every_word_sent_is_held_to_the_rate() {
    let send = &REPORT[REPORT.find("pub fn send").unwrap()..];
    let seen = send.find("p.rate.seen(moving(p), now_ms());").expect("sampled");
    let held = send.find("let w = hold(word(p), p.rate.held);").expect("held");
    assert!(
        seen < held && !send[..held].contains("power_report("),
        "sampled, then held, then sent"
    );
}
