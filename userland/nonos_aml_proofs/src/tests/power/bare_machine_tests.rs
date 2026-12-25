// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A machine with none of what the ACPI service serves best, as QEMU's own
//! is (the row acpi-small, tools/nonos_test_image/rows.toml): a PCI root, a
//! keyboard, a serial port and a power button, and no battery, AC adapter,
//! lid or thermal zone. The service finds nothing to read; the word it hands
//! the kernel says no battery, charge and adapter unknown, and no heat; the
//! bar reads it as "No battery", no time and nothing hot; and nothing is
//! owed a reading again, so the service reads no sooner than its minute.

use super::battery_text::{battery_low, battery_spoken, label, Ac, Battery as Said, TimeLeft};
use super::battery_text::{LABEL_MAX, SPOKEN_MAX};
use super::heat::heat;
use super::heat_text::Heat;
use super::laptop_read::devices;
use super::power_report as k;
use super::read::find;
use super::retry::wanted;
use super::word::{word, UNKNOWN_PERCENT};
use crate::enc::*;
use crate::rig::Rig;
use crate::thermal::zones;

/// The bare machine's DSDT: the devices every PC has, and nothing more.
fn bare() -> Rig {
    let hid = |id: u32| name_obj("_HID", &int(u64::from(id)));
    let src = cat(&[
        &device("\\_SB.PCI0", &hid(0x080A_D041)),
        &device("\\_SB.PCI0.KBD", &hid(0x0303_D041)),
        &device("\\_SB.PCI0.COM1", &hid(0x0105_D041)),
        &device("\\_SB.PWRB", &hid(0x0C0C_D041)),
    ]);
    Rig::new(&src)
}

#[test]
fn the_service_finds_no_battery_adapter_or_zone() {
    let mut r = bare();
    let found = devices(&mut r);
    assert!(found.len() >= 4, "the machine's devices are found: {}", found.len());
    let p = find(&found);
    assert!(p.batteries.is_empty() && p.adapters.is_empty());
    assert!(zones(&r.aml).is_empty());
}

#[test]
fn the_word_says_no_battery_charge_and_adapter_unknown_and_no_heat() {
    let mut r = bare();
    let p = find(&devices(&mut r));
    let w = word(&p);
    assert_eq!(w, UNKNOWN_PERCENT, "nothing but the unknown charge");
    assert_eq!(w & k::BATTERY_PRESENT, 0);
    assert_eq!(w & (k::AC_KNOWN | k::AC_ONLINE), 0, "no adapter is no adapter state");
    assert_eq!(heat(&[]), 0, "no zone is no heat");
    assert_eq!(w & !k::KNOWN_BITS, 0, "MkAcpiPower takes it");
}

#[test]
fn the_bar_says_no_battery_no_time_and_nothing_hot() {
    let mut r = bare();
    let rc = word(&find(&devices(&mut r))) as i64;
    let (b, ac, t) = (Said::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
    assert_eq!((b, ac, t), (Said::None, Ac::Unknown, TimeLeft::Idle));
    let mut l = [0u8; LABEL_MAX];
    let n = label(b, &mut l);
    assert_eq!(&l[..n], b"No battery");
    let mut s = [0u8; SPOKEN_MAX];
    let n = battery_spoken(b, ac, t, &mut s);
    assert_eq!(&s[..n], b"No battery");
    assert!(!battery_low(b, ac));
    assert_eq!(Heat::from_state(rc), Heat::Cool);
}

#[test]
fn nothing_is_owed_a_reading_so_the_service_waits_its_minute() {
    let mut r = bare();
    let p = find(&devices(&mut r));
    assert!(!wanted(&p), "no battery is unread, so no retry is due");
    // Each minute's reading gives the same word, so it is said once: the
    // service says a word only when it changes (power/report.rs).
    let first = word(&p);
    for _ in 0..1000 {
        assert_eq!(word(&p), first);
    }
}
