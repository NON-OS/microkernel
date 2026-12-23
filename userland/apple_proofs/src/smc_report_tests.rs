// NONOS Operating System (AGPL-3.0-or-later)
//! What the calls every machine has answer from an SMC: the battery word
//! as MkBatteryStatus reads it, unknown where the SMC did not say, and gone
//! once the SMC is; the lid told when it changes; and one press of the power
//! button told once, never the one that started the machine.

use crate::apple::smc_keys::Key;
use crate::apple::smc_link::Told;
use crate::apple::smc_report::{self, Button};
use crate::apple::smc_value::Value;
use crate::hardware::broker::acpi::power_report::{self as word, Battery};
use crate::smc_link_model::{run, Machine};
use crate::smc_model::Fault;

const S: u64 = 1_000_000_000;

/// Up to `to` seconds from `from`, each battery round told as the kernel does.
fn battery_rounds(m: &Machine, link: &mut Link, from: u64, to: u64) {
    for s in from..to {
        let (told, end) = run(link, m, s * S, (s + 1) * S);
        assert_eq!(end, None);
        if told.iter().any(|t| t.1 == Told::Battery) {
            smc_report::battery(|k| link.got(k), s * 1_000);
        }
    }
}

type Link<'a> = crate::apple::smc_link::Link<&'a crate::asc_mailbox_tests::Model>;

/// One test: the word is one for the whole machine.
#[test]
fn the_battery_word_says_what_the_smc_did_and_no_more() {
    let m = Machine::laptop();
    // No voltage, no battery known of, and no "absent" either.
    m.smc.borrow_mut().fault(b"B0AV", Fault::Refuse);
    let mut link = m.wake();
    battery_rounds(&m, &mut link, 0, 2);
    assert_eq!((word::state(2_000), word::battery(2_000)), (None, Battery::Unreported));

    battery_rounds(&m, &mut link, 2, 40);
    let on_battery = word::BATTERY_PRESENT | word::DISCHARGING | word::AC_KNOWN | 57;
    assert_eq!(word::state(40_000), Some(on_battery));
    assert_eq!(word::battery(40_000), Battery::Percent(57));

    m.smc.borrow_mut().fault(b"BUIC", Fault::WrongSize);
    m.smc.borrow_mut().fault(b"CHIS", Fault::Lose);
    battery_rounds(&m, &mut link, 40, 70);
    assert_eq!(word::battery(70_000), Battery::Present, "a charge not known is no number");
    assert_eq!(word::state(70_000).unwrap() & (word::AC_KNOWN | word::AC_ONLINE), 0);

    for k in [b"CHCE", b"CHCC"] {
        m.smc.borrow_mut().set(k, &[1]);
    }
    m.smc.borrow_mut().set(b"CHIS", &[1, 0, 0, 0]);
    battery_rounds(&m, &mut link, 70, 100);
    let on_charger = word::BATTERY_PRESENT | word::AC_KNOWN | word::AC_ONLINE | 57;
    assert_eq!(word::state(100_000), Some(on_charger), "charging or not is not known");

    m.smc.borrow_mut().dead = true;
    battery_rounds(&m, &mut link, 100, 300);
    assert_eq!(word::battery(300_000), Battery::Unreported, "nothing old is kept up");
}

const UP: Option<Value> = Some(Value::U32(0));
const DOWN: Option<Value> = Some(Value::U32(1));
const OPEN: Option<Value> = Some(Value::U8(0));
const CLOSED: Option<Value> = Some(Value::U8(1));

/// One round: what the shell was told of the lid (open) and of a press,
/// taking it or not.
fn round(
    b: &mut Button,
    lid: Option<Value>,
    button: Option<Value>,
    takes: bool,
) -> (Option<bool>, bool) {
    let (mut told, mut pressed) = (None, false);
    let got = |k| if k == Key::Lid { lid } else { button };
    let tell = |open| {
        told = Some(open);
        takes
    };
    let press = || {
        pressed = true;
        takes
    };
    smc_report::lid_button(b, got, tell, press);
    (told, pressed)
}

#[test]
fn a_press_is_told_once_and_not_the_one_that_started_the_machine() {
    let mut b = Button::default();
    let mut press = |g, takes| round(&mut b, None, g, takes).1;
    assert!(!press(DOWN, true) && !press(DOWN, true), "held since the start");
    assert!(!press(UP, true));
    assert!(press(DOWN, false), "the shell could not take it");
    assert!(press(DOWN, true), "so it is told again");
    assert!(!press(DOWN, true), "and then once");
    assert!(!press(None, true) && !press(DOWN, true), "not known is not up");
    assert!(!press(UP, true) && !press(None, true));
    assert!(press(DOWN, true), "up was seen before");
}

/// One test: the lid is one for the whole machine.
#[test]
fn the_lid_is_told_when_it_changes_and_only_once_known() {
    let mut b = Button::default();
    let mut lid = |g, takes| round(&mut b, g, UP, takes).0;
    assert_eq!(lid(None, true), None);
    assert!(!crate::hardware::broker::acpi::lid_state::known());
    assert_eq!((lid(OPEN, true), lid(OPEN, true)), (Some(true), None));
    assert_eq!((lid(CLOSED, false), lid(CLOSED, true)), (Some(false), Some(false)));
    assert_eq!((lid(CLOSED, true), lid(None, true)), (None, None));
    assert_eq!(lid(OPEN, true), Some(true));
}
