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

//! The charger going in or out (capsule_acpi power/read.rs `read_moved`):
//! firmware tells of it on the adapter, the battery or both, and the
//! service reads every battery's state and every adapter again on either
//! Notify, so the word, and the bar, show the charger and the charging
//! together, not the minute's reading later. A reading of the adapter alone
//! would leave the battery charging after the charger went out. And a
//! machine with no battery says "No battery" whatever its charger: never
//! that it runs on a battery.

use super::battery_text::{bar_label, battery_low, battery_spoken, Ac, Battery as Said, TimeLeft};
use super::battery_text::{LABEL_MAX, SPOKEN_MAX};
use super::laptop_read::read;
use super::laptop_regs::*;
use super::read::{read_adapter, read_moved, read_status};
use super::state::Power;
use super::steady::hold;
use super::word::*;
use crate::exec::{ExecLimits, Machine};
use crate::load::Aml;
use crate::namespace::Id;
use crate::rig::Rig;

const AT_57: [(u64, u16); 5] =
    [(RATE, 1500), (LEFT, 2565), (FULL, 4500), (DESIGN, 5000), (VOLTS, 11800)];
/// The EC's state byte: 1 discharging, 2 charging; its bits: bit 0 the
/// charger in.
const DISCHARGE: u16 = 1;
const CHARGE: u16 = 2;
const IN: u16 = 0b11;
const OUT: u16 = 0b10;

fn set(r: &mut Rig, state: u16, bits: u16) {
    r.probe.bytes.insert((3, STATE), state as u8);
    r.probe.bytes.insert((3, BITS), bits as u8);
}

/// What a Notify to the adapter read before: the adapter alone.
fn adapter_alone(r: &mut Rig, p: &mut Power) {
    let probe = &mut r.probe;
    let mut ev = |aml: &mut Aml, id, args| {
        Machine::new(aml, probe, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    for a in p.adapters.iter_mut() {
        read_adapter(a, &mut r.aml, &mut ev);
    }
}

/// What a Notify to `notified` reads now (`read_moved`): every other
/// battery's state and every adapter.
fn moved(r: &mut Rig, p: &mut Power, notified: Id) {
    let probe = &mut r.probe;
    let mut ev = |aml: &mut Aml, id, args| {
        Machine::new(aml, probe, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    read_moved(p, notified, &mut r.aml, &mut ev);
}

/// A Notify to the battery: the battery itself, as `notified` reads it,
/// then the others.
fn battery_notified(r: &mut Rig, p: &mut Power) {
    let bat = p.batteries[0].id;
    {
        let probe = &mut r.probe;
        let mut ev = |aml: &mut Aml, id, args| {
            Machine::new(aml, probe, ExecLimits::DEFAULT).evaluate(aml, id, args)
        };
        read_status(&mut p.batteries[0], &mut r.aml, &mut ev);
    }
    moved(r, p, bat);
}

/// The bar for the word as first sent after a change: its rate has not
/// held yet (capsule_acpi power/steady.rs).
fn bar(w: u64) -> String {
    let rc = hold(w, false) as i64;
    let mut buf = [0u8; LABEL_MAX];
    let n = bar_label(Said::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc), &mut buf);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn laptop_at(state: u16, bits: u16) -> (Rig, Power) {
    let regs = [&AT_57[..], &[(STATE, state), (BITS, bits)]].concat();
    let mut r = laptop(&regs);
    let p = read(&mut r);
    (r, p)
}

#[test]
fn the_charger_out_shows_with_the_charging_ended() {
    let (mut r, mut p) = laptop_at(CHARGE, IN);
    assert_eq!(bar(word(&p)), "57% Charging");
    set(&mut r, DISCHARGE, OUT);
    adapter_alone(&mut r, &mut p);
    let stale = word(&p);
    assert_eq!(stale & (AC_ONLINE | CHARGING), CHARGING, "the adapter alone: out, yet charging");
    let adapter = p.adapters[0].0;
    moved(&mut r, &mut p, adapter);
    let w = word(&p);
    assert_eq!(w & (AC_KNOWN | AC_ONLINE | CHARGING | DISCHARGING), AC_KNOWN | DISCHARGING);
    assert_eq!(bar(w), "57% Calculating", "on its battery, the rate not yet held");
}

#[test]
fn the_charger_in_shows_with_the_charging_begun() {
    let (mut r, mut p) = laptop_at(DISCHARGE, OUT);
    assert_eq!(bar(word(&p)), "57% Calculating");
    set(&mut r, CHARGE, IN);
    battery_notified(&mut r, &mut p);
    let w = word(&p);
    assert_eq!(
        w & (AC_KNOWN | AC_ONLINE | CHARGING | DISCHARGING),
        AC_KNOWN | AC_ONLINE | CHARGING
    );
    assert_eq!(bar(w), "57% Charging");
}

#[test]
fn plugged_in_and_not_charging_says_so_on_the_bar() {
    let (mut r, mut p) = laptop_at(DISCHARGE, OUT);
    set(&mut r, 0, IN);
    let adapter = p.adapters[0].0;
    moved(&mut r, &mut p, adapter);
    assert_eq!(bar(word(&p)), "57% Plugged in", "held by its firmware: not on its battery");
    let full = [(STATE, 0), (BITS, IN), (LEFT, 4500), (FULL, 4500), (DESIGN, 5000)];
    assert_eq!(bar(word(&read(&mut laptop(&full)))), "100% Plugged in");
}

#[test]
fn a_notify_to_the_battery_alone_reads_the_charger_too() {
    let (mut r, mut p) = laptop_at(CHARGE, IN);
    set(&mut r, DISCHARGE, OUT);
    battery_notified(&mut r, &mut p);
    let w = word(&p);
    assert_eq!(
        w & (AC_KNOWN | AC_ONLINE | CHARGING | DISCHARGING),
        AC_KNOWN | DISCHARGING,
        "not still on AC"
    );
    assert_eq!(bar(w), "57% Calculating");
}

#[test]
fn a_machine_with_no_battery_never_says_it_runs_on_one() {
    for ac in [0, AC_KNOWN, AC_KNOWN | AC_ONLINE] {
        let w = UNKNOWN_PERCENT | ac;
        let rc = w as i64;
        let (b, a, t) = (Said::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
        assert_eq!(b, Said::None, "{w:#x}");
        assert_eq!(bar(w), "No battery", "{w:#x}");
        let mut s = [0u8; SPOKEN_MAX];
        let n = battery_spoken(b, a, t, &mut s);
        assert_eq!(&s[..n], b"No battery", "{w:#x}");
        assert!(!battery_low(b, a));
    }
}
