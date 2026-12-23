// NONOS Operating System (AGPL-3.0-or-later)
//! The word MkBatteryStatus answers from, whose bits are written out here,
//! from a poll of a model SMC: each reason a battery is used in its place,
//! and what was not read not known, never 0.

use crate::apple::smc_battery::report_word;
use crate::apple::smc_poll::Poll;
use crate::apple::smc_rounds::KEYS;
use crate::smc_model::{Fault, Model};
use crate::smc_poll_tests::{ready, round};

const PRESENT: u64 = 1 << 8;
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
