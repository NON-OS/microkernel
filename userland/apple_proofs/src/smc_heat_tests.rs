// NONOS Operating System (AGPL-3.0-or-later)
//! The temperatures of the SMC from the model to the thermal word of the
//! kernel: a float agrees with the FP unit, what is no temperature is not
//! known, the hottest counts, and no reading says a mark was passed. The
//! numbers are made up: none has been read from an M5.

use crate::apple::smc_first_read as first_read;
use crate::apple::smc_heat::{tenths_c, SENSORS};
use crate::apple::smc_keys::Key;
use crate::apple::smc_link::Told;
use crate::apple::smc_report;
use crate::apple::smc_value::Value;
use crate::hardware::broker::acpi::critical_watch::Action;
use crate::hardware::broker::acpi::thermal_watch;
use crate::smc_link_model::{run, Machine};
use crate::smc_model::{Fault, Model};

const S: u64 = 1_000_000_000;

fn float(c: f32) -> Option<u32> {
    tenths_c(Key::BatteryHotspot, Some(Value::U32(c.to_bits())))
}

fn below(c: f32) -> f32 {
    f32::from_bits(c.to_bits() - 1)
}

fn above(c: f32) -> f32 {
    f32::from_bits(c.to_bits() + 1)
}

#[test]
fn a_float_is_its_tenths_cut_off() {
    for bits in (1f32.to_bits()..=150f32.to_bits()).step_by(997) {
        let want = (f64::from(f32::from_bits(bits)) * 10.0) as u32;
        assert_eq!(float(f32::from_bits(bits)), Some(want), "{bits:#x}");
    }
    assert_eq!((float(1.0), float(31.25), float(150.0)), (Some(10), Some(312), Some(1500)));
}

#[test]
fn what_is_no_temperature_is_not_known() {
    let odd = [0.0, -0.0, -31.0, f32::NAN, -f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX];
    for c in odd.into_iter().chain([below(1.0), above(150.0)]) {
        assert_eq!(float(c), None, "{c}");
    }
    // An integer of four bytes, were a key to hold one.
    for n in [1, 31, 3_100, 31_000, 0xffff_ffff] {
        assert_eq!(tenths_c(Key::ChargerHeat, Some(Value::U32(n))), None, "{n}");
    }
}

#[test]
fn the_battery_is_in_tenths_of_a_kelvin() {
    let at = |k| tenths_c(Key::BatteryHeat, Some(Value::U16(k)));
    assert_eq!((at(2741), at(2742), at(3044)), (None, Some(10), Some(312)));
    assert_eq!((at(4232), at(4233), at(0), at(0xffff)), (Some(1500), None, None, None));
}

#[test]
fn only_a_temperature_key_of_its_own_type_gives_one() {
    let hot = Value::U32(40f32.to_bits());
    assert_eq!(tenths_c(Key::NoPower, Some(hot)), None);
    assert_eq!(tenths_c(Key::BatteryHeat, Some(hot)), None);
    assert_eq!(tenths_c(Key::FlashHeat, Some(Value::U16(3044))), None);
    assert_eq!(tenths_c(Key::FlashHeat, None), None);
    for key in SENSORS {
        assert!(tenths_c(key, Some(hot)).is_some() || key == Key::BatteryHeat, "{key:?}");
    }
}

fn warm(m: &mut Model) {
    m.set(b"B0AT", &3_032u16.to_le_bytes());
    for (key, c) in [(b"TB0T", 31.5f32), (b"TCHP", 44.25), (b"TW0P", 38.0), (b"TH0x", 29.0)] {
        m.set(key, &c.to_le_bytes());
    }
}

/// What the kernel holds after each reading of the slow keys, second by second.
fn read(m: &Machine, link: &mut Link, from: u64, to: u64) {
    for s in from..to {
        let (told, end) = run(link, m, s * S, (s + 1) * S);
        assert_eq!(end, None);
        if told.iter().any(|t| t.1 == Told::Battery) {
            smc_report::heat(|k| link.got(k), s * 1_000);
        }
    }
}

type Link<'a> = crate::apple::smc_link::Link<&'a crate::asc_mailbox_tests::Model>;

#[test]
fn the_kernel_keeps_the_hottest_and_no_mark() {
    let m = Machine::laptop();
    let mut link = m.wake();
    read(&m, &mut link, 0, 2);
    assert_eq!(thermal_watch::latest(2_000), None, "an SMC without the keys says nothing");

    warm(&mut m.smc.borrow_mut());
    read(&m, &mut link, 2, 35);
    assert_eq!(thermal_watch::latest(35_000), Some(2732 + 442));

    // The hottest is lost, refused or of another size: the next one counts.
    for (n, fault) in [Fault::Lose, Fault::Refuse, Fault::WrongSize].into_iter().enumerate() {
        m.smc.borrow_mut().fault(b"TCHP", fault);
        let from = 35 + 35 * n as u64;
        read(&m, &mut link, from, from + 30);
        assert_eq!(thermal_watch::latest(from * 1_000), Some(2732 + 380), "{n}");
        read(&m, &mut link, from + 30, from + 35);
    }

    // However hot, no mark: nothing asks for a shutdown.
    m.smc.borrow_mut().set(b"TCHP", &150f32.to_le_bytes());
    read(&m, &mut link, 140, 180);
    let word = thermal_watch::latest(180_000).unwrap();
    assert_eq!(word, 2732 + 1500);
    assert!(!thermal_watch::alarming(word));
    assert_eq!(thermal_watch::tick(u64::MAX), Action::Nothing);

    m.smc.borrow_mut().dead = true;
    read(&m, &mut link, 180, 400);
    assert_eq!(thermal_watch::latest(400_000), None, "nothing old is kept up");
}

#[test]
fn a_boot_says_which_keys_gave_nothing_and_how_warm_the_rest_are() {
    let said = |m: &Machine| {
        let mut link = m.wake();
        run(&mut link, m, 0, 2 * S);
        let line = |l: Option<first_read::Line>| l.map(|l| l.text().to_owned());
        (line(first_read::silent(|k| link.got(k))), line(first_read::heat(|k| link.got(k))))
    };
    let m = Machine::laptop();
    let none = "no value from AC-i BSFC CHSC B0TE B0TF B0AT TB0T TCHP TW0P TH0x";
    assert_eq!(said(&m), (Some(none.into()), None));

    let m = Machine::laptop();
    warm(&mut m.smc.borrow_mut());
    m.smc.borrow_mut().set(b"TH0x", &120f32.to_le_bytes());
    m.smc.borrow_mut().set(b"TW0P", &1f32.to_le_bytes());
    let (silent, heat) = said(&m);
    assert_eq!(silent.unwrap(), "no value from AC-i BSFC CHSC B0TE B0TF");
    assert_eq!(
        heat.unwrap(),
        "temperatures in C: B0AT 30.0 TB0T 31.5 TCHP 44.2 TW0P 1.0 TH0x 120.0"
    );

    assert!(first_read::silent(|_| Some(Value::U8(0))).is_none());
    let all = first_read::silent(|_| None).unwrap();
    assert!(all.text().ends_with(" TH0x"), "room for every key: {}", all.text());
}
