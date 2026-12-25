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

//! Two batteries charging, and the one in the bay taken out mid-charge, as
//! capsule_acpi reads it (its power/read.rs, word.rs and steady.rs mounted)
//! and as the bar, About and Settings' Power card then say it (their own
//! battery_text, battery.rs and state/power.rs): while both are in, the charge weighed over both and no
//! time, since two moving at once give none; once one is out, the one
//! left's own charge and, once its rate held, its own time to full; never
//! the charge or the time of the battery no longer there.

use super::about_battery::rows;
use super::battery_text::{
    bar_label, battery_spoken, label, Ac, Battery as Said, TimeLeft, LABEL_MAX, SPOKEN_MAX,
};
use super::laptop_read::read;
use super::laptop_two::*;
use super::read::{read_moved, read_notified, read_status};
use super::settings_power::{battery as card_battery, battery_said, battery_value};
use super::state::Power;
use super::steady::{hold, Steady, STEADY_MS};
use super::word::*;
use crate::exec::{ExecLimits, Machine};
use crate::load::Aml;
use crate::rig::Rig;

/// _BST state: bit 1 charging, none of them neither.
const CHARGING_NOW: u8 = 2;
const IDLE: u8 = 0;
/// Rate, remaining, last full, design (mA, mAh) and design voltage (mV).
/// BAT0 at 40%, a 4500 mAh charge; BAT1 at 70% of 3000 mAh, alike volts,
/// so their energies weigh 3 to 2: (40 * 3 + 70 * 2) / 5 = 52%.
const BAT0_AT_40: [u16; 5] = [1500, 1800, 4500, 5000, 11800];
const BAT0_FULL: [u16; 5] = [0, 4500, 4500, 5000, 11800];
const BAT1_AT_70: [u16; 5] = [1000, 2100, 3000, 3500, 11800];
/// BAT0's time to full: 2700 mAh still to go at 1500 mA.
const BAT0_TO_FULL_MIN: u64 = 2700 * 60 / 1500;

/// The bay battery: the one whose design is BAT1's.
fn bay_battery(p: &Power) -> usize {
    let design = |b: &&super::state::Battery| b.info.as_ref().and_then(|i| i.design_capacity);
    let at = p.batteries.iter().position(|b| design(&b) == Some(u32::from(BAT1_AT_70[3])));
    at.expect("BAT1 read at start")
}

/// A Notify on BAT1, handled as the capsule handles it: its own _STA,
/// _BIX on need and _BST, then every other battery and the adapter again.
fn notify_bay(r: &mut Rig, p: &mut Power, at: usize, value: u8) {
    let probe = &mut r.probe;
    let mut ev = |aml: &mut Aml, id, args| {
        Machine::new(aml, probe, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    let b = &mut p.batteries[at];
    let (sta, _) = read_notified(b, &mut r.aml, &mut ev, value);
    assert!(sta.is_ok(), "{sta:?}");
    read_status(b, &mut r.aml, &mut ev);
    let id = b.id;
    read_moved(p, id, &mut r.aml, &mut ev);
}

/// The one battery moving and its rate, as the capsule hands it to Steady.
fn moving(p: &Power) -> Option<(bool, u32)> {
    let mut m = p.batteries.iter().filter_map(|b| b.status.as_ref());
    let mut m = m.by_ref().filter(|s| s.charging || s.discharging);
    let s = m.next()?;
    if m.next().is_some() {
        return None;
    }
    Some((s.charging, s.rate.filter(|r| *r > 0)?))
}

/// The word sent at each minute's reading from `from_ms` for `minutes`.
fn sent_over(p: &Power, rate: &mut Steady, from_ms: u64, minutes: u64) -> Vec<u64> {
    (0..minutes)
        .map(|m| {
            rate.seen(moving(p), from_ms + m * 60_000);
            hold(word(p), rate.held)
        })
        .collect()
}

/// The bar's label, its spoken words, and About's three rows.
fn said(sent: u64) -> (String, String, [String; 3]) {
    let rc = sent as i64;
    let (b, ac, t) = (Said::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
    let mut l = [0u8; LABEL_MAX];
    let n = bar_label(b, ac, t, &mut l);
    let bar = String::from_utf8(l[..n].to_vec()).unwrap();
    let mut s = [0u8; SPOKEN_MAX];
    let n = battery_spoken(b, ac, t, &mut s);
    let spoken = String::from_utf8(s[..n].to_vec()).unwrap();
    let mut pct = [0u8; 4];
    let about = rows(rc, &mut pct).map(|r| String::from_utf8(r.to_vec()).unwrap());
    (bar, spoken, about)
}

/// Settings' Power card: its short value, and the whole line the serial
/// log keeps.
fn card(sent: u64) -> (String, String) {
    let b = card_battery(sent as i64);
    let put = |(p, w, _): (Option<u8>, &str, _)| p.map_or(String::new(), |p| p.to_string()) + w;
    (put(battery_value(b)), put(battery_said(b)))
}

fn both_charging() -> (Rig, Power) {
    let mut r = two_battery_laptop();
    set_battery(&mut r, B0, CHARGING_NOW, BAT0_AT_40);
    set_battery(&mut r, B1, CHARGING_NOW, BAT1_AT_70);
    set_bits(&mut r, AC | BAT1_IN);
    let p = read(&mut r);
    assert_eq!(p.batteries.len(), 2, "both found");
    assert!(p.batteries.iter().all(|b| b.present && b.info.is_some() && b.status.is_some()));
    (r, p)
}

#[test]
fn two_charging_say_the_charge_over_both_and_no_time() {
    let (_, p) = both_charging();
    let w = word(&p);
    assert_eq!(w & 0xFF, 52, "{w:#x}: weighed over both");
    assert_ne!(w & (BATTERY_PRESENT | CHARGING | AC_ONLINE | AC_KNOWN), 0);
    assert_eq!(w & DISCHARGING, 0, "{w:#x}");
    assert_eq!(w & (MINUTES_KNOWN | CALCULATING), 0, "{w:#x}: two moving give no time");
    for sent in sent_over(&p, &mut Steady::default(), 0, 2 * STEADY_MS / 60_000 + 2) {
        assert_eq!(sent, w, "no rate to hold, nothing held back");
        let (bar, spoken, about) = said(sent);
        assert!(bar.starts_with("52% Charging"), "{bar}");
        assert!(!bar.contains("left") && !bar.contains("Calculating"), "{bar}");
        assert!(spoken.starts_with("Battery 52%, charging"), "{spoken}");
        assert_eq!(about, ["52%", "Charging", "Online"]);
        assert_eq!(card(sent), ("52%, charging".into(), "52%, charging".into()));
    }
}

#[test]
fn the_bay_battery_taken_out_mid_charge_leaves_the_other_alone_said() {
    for value in [0x80, 0x81, 0x00] {
        let (mut r, mut p) = both_charging();
        let mut rate = Steady::default();
        sent_over(&p, &mut rate, 0, 3);
        let at = bay_battery(&p);
        set_bits(&mut r, AC);
        notify_bay(&mut r, &mut p, at, value);
        let gone = &p.batteries[at];
        assert!(!gone.present && gone.info.is_none() && gone.status.is_none(), "{value:#x}");
        let w = word(&p);
        assert_eq!(w & 0xFF, 40, "{value:#x} {w:#x}: BAT0's own charge, never 52 or 70");
        assert_ne!(w & CHARGING, 0, "{value:#x}: BAT0 still charges");
        assert_ne!(w & MINUTES_KNOWN, 0, "{value:#x}: one moving, a time");
        assert_eq!((w >> MINUTES_SHIFT) & 0xFFFF, BAT0_TO_FULL_MIN, "{value:#x}");
        let sent = sent_over(&p, &mut rate, 3 * 60_000, STEADY_MS / 60_000 + 2);
        let (first, last) = (sent[0], *sent.last().unwrap());
        assert_eq!(first & (MINUTES_KNOWN | CALCULATING), CALCULATING, "{value:#x}: held back");
        assert_eq!(last, w, "{value:#x}: its time once the rate held");
        let (bar, spoken, about) = said(first);
        assert_eq!(bar, "40% Charging", "{value:#x}: no time until it holds");
        assert!(spoken.starts_with("Battery 40%, charging, calculating"), "{spoken}");
        assert_eq!(about, ["40%", "Charging", "Online"], "{value:#x}");
        assert_eq!(card(first), ("40%, charging".into(), "40%, charging".into()));
        let (bar, spoken, about) = said(last);
        assert_eq!(bar, "40% Charging", "{value:#x}: the bar gives a time on battery alone");
        assert!(spoken.starts_with("Battery 40%, charging, full in about 1 hour 50"), "{spoken}");
        assert_eq!(about, ["40%", "Charging", "Online"], "{value:#x}");
        assert_eq!(card(last), ("40%, charging".into(), "40%, charging".into()));
        for s in [&bar, &spoken] {
            assert!(!s.contains("52") && !s.contains("70"), "{value:#x}: {s}");
        }
    }
}

#[test]
fn the_bay_battery_put_back_is_weighed_in_again_and_the_time_goes() {
    let (mut r, mut p) = both_charging();
    let at = bay_battery(&p);
    set_bits(&mut r, AC);
    notify_bay(&mut r, &mut p, at, 0x80);
    let mut rate = Steady::default();
    sent_over(&p, &mut rate, 0, STEADY_MS / 60_000 + 2);
    assert_ne!(word(&p) & MINUTES_KNOWN, 0);
    set_bits(&mut r, AC | BAT1_IN);
    notify_bay(&mut r, &mut p, at, 0x80);
    let b = &p.batteries[at];
    assert!(b.present && b.info.is_some() && b.status.is_some(), "read whole again");
    let w = word(&p);
    assert_eq!(w & 0xFF, 52, "{w:#x}");
    assert_eq!(w & (MINUTES_KNOWN | CALCULATING), 0, "{w:#x}: two moving again");
    let sent = sent_over(&p, &mut rate, STEADY_MS + 120_000, 1)[0];
    let (bar, _, about) = said(sent);
    assert!(bar.starts_with("52% Charging") && !bar.contains("left"), "{bar}");
    assert_eq!(about, ["52%", "Charging", "Online"]);
    assert_eq!(card(sent), ("52%, charging".into(), "52%, charging".into()));
}

#[test]
fn the_charging_one_taken_out_leaves_a_full_one_not_charging() {
    let mut r = two_battery_laptop();
    set_battery(&mut r, B0, IDLE, BAT0_FULL);
    set_battery(&mut r, B1, CHARGING_NOW, BAT1_AT_70);
    set_bits(&mut r, AC | BAT1_IN);
    let mut p = read(&mut r);
    let w = word(&p);
    assert_eq!(w & 0xFF, 88, "{w:#x}: (100 * 3 + 70 * 2) / 5");
    assert_ne!(w & CHARGING, 0, "{w:#x}: BAT1 charges");
    let at = bay_battery(&p);
    set_bits(&mut r, AC);
    notify_bay(&mut r, &mut p, at, 0x80);
    let w = word(&p);
    assert_eq!(w & 0xFF, 100, "{w:#x}");
    assert_eq!(w & (CHARGING | DISCHARGING | MINUTES_KNOWN), 0, "{w:#x}: nothing moves");
    let sent = sent_over(&p, &mut Steady::default(), 0, 1)[0];
    let (bar, spoken, about) = said(sent);
    assert!(!bar.contains("Charging") && !bar.contains("left"), "{bar}");
    assert!(spoken.starts_with("Battery 100%"), "{spoken}");
    assert_eq!(about, ["100%", "Not charging", "Online"]);
    assert_eq!(card(sent), ("100%, full".into(), "100%, full".into()), "plugged in, full");
}
