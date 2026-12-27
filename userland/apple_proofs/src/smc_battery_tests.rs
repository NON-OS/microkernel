// NONOS Operating System (AGPL-3.0-or-later)
//! The word MkBatteryStatus answers from, whose bits are written out here,
//! from a poll of a model SMC: each reason a battery is used in its place,
//! and what was not read not known, never 0.

use crate::apple::smc_battery::report_word;
use crate::apple::smc_poll::Poll;
use crate::apple::smc_rounds::KEYS;
use crate::battery_reading::{Ac, Battery, TimeLeft};
use crate::smc_model::{Fault, Model};
use crate::smc_poll_tests::{ready, round};

const PRESENT: u64 = 1 << 8;
const CHARGING: u64 = 1 << 9;
const DISCHARGING: u64 = 1 << 10;
const ONLINE: u64 = 1 << 11;
const KNOWN: u64 = 1 << 12;

/// The word from `m`, the keys in `lost` never answering.
fn word(mut m: Model, lost: &[&[u8; 4]]) -> Option<u64> {
    lost.iter().for_each(|k| m.fault(k, Fault::Lose));
    let mut p = Poll::new(KEYS);
    round(&mut p, &mut ready(), &mut m, 0);
    report_word(|k| p.got(k))
}

fn with(key: &[u8; 4], bytes: &[u8]) -> Option<u64> {
    let mut m = Model::plugged();
    m.set(key, bytes);
    word(m, &[])
}

#[test]
fn the_word_says_what_is_known() {
    assert_eq!(word(Model::laptop(), &[]), Some(57 | PRESENT | DISCHARGING | KNOWN));
    let plugged = 57 | PRESENT | KNOWN | ONLINE;
    let lost = |k| word(Model::plugged(), &[k]);
    assert_eq!(word(Model::plugged(), &[]), Some(plugged));
    assert_eq!(lost(b"BUIC"), Some(plugged | 0xff));
    assert_eq!(lost(b"CHIS"), Some(57 | PRESENT));
    assert_eq!(lost(b"B0AV"), None, "no word, not the word for no battery");
    for k in [b"CH0R", b"CHCE", b"CHCC", b"AC-i"] {
        assert_eq!(lost(k), Some(plugged), "{k:?} says nothing");
    }
    assert_eq!(with(b"BUIC", &[101]), Some(plugged | 0xff), "no charge");
    assert_eq!(with(b"BUIC", &[100]), Some(100 | PRESENT | KNOWN | ONLINE));
    assert_eq!(report_word(|_| None), None);
}

#[test]
fn each_reason_alone_says_the_battery_is_used() {
    let cases: [(&[u8; 4], &[u8], bool); 8] = [
        (b"CH0R", &[0x10, 0, 0, 0], true),
        (b"CH0R", &[0, 1, 0, 0], false),
        (b"CH0R", &[0, 0x81, 0, 0], true),
        (b"CH0R", &[0, 0, 1, 0], false),
        (b"CHCE", &[0], true),
        (b"CHCC", &[0], true),
        (b"AC-i", &[99, 0], true),
        (b"AC-i", &[100, 0], false),
    ];
    for (key, bytes, used) in cases {
        assert_eq!(with(key, bytes).unwrap() & DISCHARGING != 0, used, "{key:?} {bytes:?}");
    }
}

/// On a charger that charges, 95 minutes until full and no time until empty.
fn charging() -> Model {
    let mut m = Model::plugged();
    for (key, bytes) in
        [(b"BSFC", &[0][..]), (b"CHSC", &[1]), (b"B0TE", &[0xff, 0xff]), (b"B0TF", &[95, 0])]
    {
        m.set(key, bytes);
    }
    m
}

fn time(minutes: u64) -> u64 {
    1 << 13 | minutes << 16
}

#[test]
fn it_is_charged_only_when_every_key_of_it_says_so() {
    let held = 57 | PRESENT | KNOWN | ONLINE;
    assert_eq!(word(charging(), &[]), Some(held | CHARGING | time(95)));
    for k in [b"BSFC", b"CHSC", b"CHCE", b"CHCC"] {
        assert_eq!(word(charging(), &[k]), Some(held), "{k:?} not known");
    }
    for (k, v) in [(b"BSFC", 1), (b"CHSC", 0)] {
        let mut m = charging();
        m.set(k, &[v]);
        assert_eq!(word(m, &[]), Some(held), "{k:?}");
    }
    // The flag still set with the charger gone: the battery is used.
    let mut m = charging();
    m.set(b"CHCE", &[0]);
    assert_eq!(word(m, &[]), Some(held | DISCHARGING), "and no time until empty");
}

#[test]
fn the_time_left_is_that_of_the_way_the_charge_goes() {
    let mut m = Model::laptop();
    m.set(b"B0TE", &300u16.to_le_bytes());
    m.set(b"B0TF", &[7, 0]);
    let used = 57 | PRESENT | KNOWN | DISCHARGING;
    assert_eq!(word(m, &[]), Some(used | time(300)));
    for bytes in [&[0xff, 0xff][..], &[44], &[44, 1, 0, 0]] {
        let mut m = Model::laptop();
        m.set(b"B0TE", bytes);
        assert_eq!(word(m, &[]), Some(used), "{bytes:?} is no time");
    }
    let mut held = Model::plugged();
    held.set(b"B0TF", &[7, 0]);
    held.set(b"B0TE", &[7, 0]);
    assert_eq!(word(held, &[]).unwrap() >> 13, 0, "neither charged nor used");
}

#[test]
fn the_desktop_reads_the_word_as_it_was_meant() {
    let read = |m| {
        let w = word(m, &[]).unwrap() as i64;
        (Battery::from_state(w), Ac::from_state(w), TimeLeft::from_state(w))
    };
    assert_eq!(read(charging()), (Battery::Charging(57), Ac::Online, TimeLeft::ToFull(95)));
    let mut m = Model::laptop();
    assert_eq!(read(Model::plugged()), (Battery::Percent(57), Ac::Online, TimeLeft::Idle));
    m.set(b"B0TE", &[25, 0]);
    assert_eq!(read(m), (Battery::Percent(57), Ac::Offline, TimeLeft::ToEmpty(25)));
}
