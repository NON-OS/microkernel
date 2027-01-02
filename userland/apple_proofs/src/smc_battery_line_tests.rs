// NONOS Operating System (AGPL-3.0-or-later)
//! The line of the boot log with the battery, the charger and the lid: what
//! an SMC model gave at its first reading, and "not read" for each key that
//! was refused, lost or of another size. The numbers are made up: none has
//! been read from an M5.

use crate::apple::smc_battery_line::battery_line;
use crate::apple::smc_keys::Key;
use crate::apple::smc_link::Told;
use crate::apple::smc_value::Value;
use crate::smc_link_model::{run, Machine};
use crate::smc_model::{Fault, Model};

const S: u64 = 1_000_000_000;
/// More than any key is asked for in the seconds of `said`.
const ASKS: usize = 400;

/// The line of a machine at the end of its first battery round.
fn said(smc: Model) -> String {
    let m = Machine::laptop();
    *m.smc.borrow_mut() = smc;
    let mut link = m.wake();
    let (told, end) = run(&mut link, &m, 0, 20 * S);
    assert_eq!(end, None);
    assert!(told.iter().any(|t| t.1 == Told::Battery), "the first round is over");
    battery_line(|k| link.got(k)).text().to_owned()
}

#[test]
fn the_first_reading_says_battery_charger_and_lid() {
    assert_eq!(said(Model::laptop()), "battery 57 %, charger out, lid open");
    let mut m = Model::plugged();
    m.set(b"BUIC", &[100]);
    m.set(b"MSLD", &[1]);
    assert_eq!(said(m), "battery 100 %, charger in, lid closed");
}

#[test]
fn a_key_that_gave_no_value_is_said_to_be_not_read() {
    for fault in [Fault::Refuse, Fault::WrongSize, Fault::Lose] {
        for (key, line) in [
            (b"BUIC", "battery not read, charger out, lid open"),
            (b"CHIS", "battery 57 %, charger not read, lid open"),
            (b"MSLD", "battery 57 %, charger out, lid not read"),
        ] {
            let mut m = Model::laptop();
            // The lid is asked for about every 100 ms: each time the same.
            (0..ASKS).for_each(|_| m.fault(key, fault));
            assert_eq!(said(m), line);
        }
    }
    let none = battery_line(|_| None);
    assert_eq!(none.text(), "battery not read, charger not read, lid not read");
}

#[test]
fn every_charge_is_said_as_it_is_and_past_full_is_no_charge() {
    for p in 0..=u8::MAX {
        let line = battery_line(|k| (k == Key::Percent).then_some(Value::U8(p)));
        let charge = if p > 100 { "out of range".into() } else { format!("{p} %") };
        let wanted = format!("battery {charge}, charger not read, lid not read");
        assert_eq!(line.text(), wanted);
    }
}
