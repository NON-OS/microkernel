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

//! The battery SSDT that tools/nonos_qemu/battery.py writes for a QEMU
//! guest, loaded over an empty DSDT and read by the ACPI capsule's own
//! code: the charge, the direction and the adapter reach the kernel's word
//! as a laptop's would. The fixtures are that tool's output, held equal to
//! it by tools/nonos_qemu/test_battery.py.

use super::laptop_read::read;
use super::power_report as k;
use super::word::{word, MINUTES_KNOWN, MINUTES_SHIFT};
use crate::exec::{ExecLimits, Machine};
use crate::rig::Rig;

fn guest(hex: &str) -> Rig {
    let hex = hex.trim();
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let mut r = Rig::new(&[]);
    let mut m = Machine::new(&mut r.aml, &mut r.probe, ExecLimits::DEFAULT);
    m.load_table(&mut r.aml, bytes).expect("the battery SSDT loads");
    r
}

fn word_of(hex: &str) -> u64 {
    let p = read(&mut guest(hex));
    assert_eq!((p.batteries.len(), p.adapters.len()), (1, 1), "one battery, one adapter");
    word(&p)
}

#[test]
fn a_guest_at_five_percent_reads_as_discharging_off_the_charger() {
    let w = word_of(include_str!("qemu_battery/low.hex"));
    assert_eq!(w & k::PERCENT_MASK, 5);
    let to_empty = MINUTES_KNOWN | (100 << MINUTES_SHIFT);
    assert_eq!(w & !k::PERCENT_MASK, k::BATTERY_PRESENT | k::DISCHARGING | k::AC_KNOWN | to_empty);
}

#[test]
fn a_charging_guest_reads_as_charging_on_the_charger() {
    let w = word_of(include_str!("qemu_battery/charging.hex"));
    assert_eq!(w & k::PERCENT_MASK, 40);
    let to_full = MINUTES_KNOWN | (1200 << MINUTES_SHIFT);
    let flags = k::BATTERY_PRESENT | k::CHARGING | k::AC_KNOWN | k::AC_ONLINE;
    assert_eq!(w & !k::PERCENT_MASK, flags | to_full);
}

#[test]
fn a_full_or_held_guest_reads_as_on_the_charger_and_not_charging() {
    for (hex, pc) in
        [(include_str!("qemu_battery/full.hex"), 100), (include_str!("qemu_battery/held.hex"), 80)]
    {
        let w = word_of(hex);
        assert_eq!(w & k::PERCENT_MASK, pc);
        assert_eq!(w & !k::PERCENT_MASK, k::BATTERY_PRESENT | k::AC_KNOWN | k::AC_ONLINE);
    }
}

#[test]
fn every_guest_word_is_one_the_kernel_takes() {
    for hex in [
        include_str!("qemu_battery/low.hex"),
        include_str!("qemu_battery/charging.hex"),
        include_str!("qemu_battery/full.hex"),
        include_str!("qemu_battery/held.hex"),
    ] {
        assert_eq!(word_of(hex) & !k::KNOWN_BITS, 0);
    }
}
