// NONOS Operating System (AGPL-3.0-or-later)
//! What the calls every machine has answer from an SMC: the battery word
//! as MkBatteryStatus reads it, unknown where the SMC did not say, and gone
//! once the SMC is.

use crate::apple::smc_link::Told;
use crate::apple::smc_report;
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
