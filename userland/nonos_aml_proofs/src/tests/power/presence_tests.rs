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

//! A battery taken out and put back, as capsule_acpi reads it (its
//! power/read.rs and word.rs mounted): whatever the Notify value firmware
//! sends with it, 0x80 alone, 0x81, or a bus or device check, _STA is read
//! again, so a battery taken out reports no charge at all, never the one
//! it had, and one put back is read whole again.

use super::laptop_read::{devices, read};
use super::laptop_regs::*;
use super::read::{find, read_notified, read_status};
use super::state::Power;
use super::word::*;
use crate::exec::{ExecLimits, Machine};
use crate::load::Aml;
use crate::rig::Rig;

const AT_57: [(u64, u16); 7] = [
    (RATE, 1500),
    (LEFT, 2565),
    (FULL, 4500),
    (DESIGN, 5000),
    (VOLTS, 11800),
    (STATE, 1),
    (BITS, 0b100),
];

/// The battery's bit in the bay, the adapter and lid bits as they were.
fn bay(r: &mut Rig, battery_in: bool) {
    let bits = r.probe.bytes.get(&(3, BITS)).copied().unwrap_or(0) & !0b100;
    r.probe.bytes.insert((3, BITS), bits | if battery_in { 0b100 } else { 0 });
}

/// A Notify on the battery, handled as the capsule handles it.
fn notify(r: &mut Rig, p: &mut Power, value: u8) -> bool {
    let probe = &mut r.probe;
    let mut ev = |aml: &mut Aml, id, args| {
        Machine::new(aml, probe, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    let b = &mut p.batteries[0];
    let (sta, info) = read_notified(b, &mut r.aml, &mut ev, value);
    assert!(sta.is_ok(), "{sta:?}");
    read_status(b, &mut r.aml, &mut ev);
    info
}

#[test]
fn a_battery_taken_out_reports_no_charge_whatever_the_notify() {
    for value in [0x80, 0x81, 0x00, 0x01] {
        let mut r = removable_laptop(&AT_57);
        let mut p = read(&mut r);
        assert_eq!(word(&p) & 0xFF, 57, "in the bay at first");
        assert_ne!(word(&p) & BATTERY_PRESENT, 0);
        bay(&mut r, false);
        notify(&mut r, &mut p, value);
        let b = &p.batteries[0];
        assert!(!b.present && b.info.is_none() && b.status.is_none(), "{value:#x}");
        let w = word(&p);
        assert_eq!(w & BATTERY_PRESENT, 0, "{value:#x}: not present");
        assert_eq!(w & 0xFF, UNKNOWN_PERCENT, "{value:#x}: no charge, never the 57% it had");
        assert_eq!(w & (CHARGING | DISCHARGING), 0, "{value:#x}");
    }
}

#[test]
fn a_battery_put_back_is_read_whole_again() {
    for value in [0x80, 0x81, 0x00] {
        let mut r = removable_laptop(&AT_57);
        let mut p = read(&mut r);
        bay(&mut r, false);
        notify(&mut r, &mut p, 0x80);
        bay(&mut r, true);
        assert!(notify(&mut r, &mut p, value), "{value:#x}: its information read again");
        let b = &p.batteries[0];
        assert!(b.present && b.info.is_some() && b.status.is_some(), "{value:#x}");
        assert_eq!(word(&p) & 0xFF, 57, "{value:#x}");
    }
}

#[test]
fn a_battery_left_in_reads_its_information_only_on_0x81() {
    let mut r = removable_laptop(&AT_57);
    let mut p = read(&mut r);
    assert!(!notify(&mut r, &mut p, 0x80), "0x80: its state alone");
    assert!(notify(&mut r, &mut p, 0x81), "0x81: its information too");
    assert_eq!(word(&p) & 0xFF, 57);
}

#[test]
fn a_bay_found_empty_at_start_is_no_battery() {
    let regs: Vec<_> = AT_57.iter().map(|&(a, v)| (a, if a == BITS { 0 } else { v })).collect();
    let mut r = removable_laptop(&regs);
    let p = read(&mut r);
    assert!(!p.batteries[0].present);
    assert_eq!(word(&p) & (BATTERY_PRESENT | 0xFF), UNKNOWN_PERCENT);
    let _ = find(&devices(&mut r));
}
