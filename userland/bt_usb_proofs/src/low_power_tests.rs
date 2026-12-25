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

//! On a low battery each look listens 30 ms of every 1.28 s instead of 30 ms
//! of every 60 ms, still passive, unless a new device may pair: the person
//! is then waiting on the look, so it takes the usual scan. A keyboard
//! advertising is still found with the low-duty scan. This host never
//! advertises, on any battery: no command it sends sets up or turns on
//! advertising (Vol 4, Part E, 7.8.5 to 7.8.9 and 7.8.53 to 7.8.61).

use crate::air::Act;
use crate::fixture::{air, keyboard, link};
use crate::fixture_link::plain;
use crate::link::{find_hid_with, look_scan};
use nonos_bt_hci::host::{DEFAULT_SCAN, LOW_POWER_SCAN};

#[test]
fn a_low_battery_looks_with_the_low_duty_scan_unless_pairing() {
    assert_eq!(look_scan(true, false), LOW_POWER_SCAN);
    assert_eq!(look_scan(true, true), DEFAULT_SCAN, "pairing takes the usual scan");
    assert_eq!(look_scan(false, false), DEFAULT_SCAN);
    assert_eq!(look_scan(false, true), DEFAULT_SCAN);
    assert!(LOW_POWER_SCAN.valid());
    let duty = |s: nonos_bt_hci::host::Scan| f64::from(s.window) / f64::from(s.interval);
    assert!(duty(LOW_POWER_SCAN) < 0.03 && duty(DEFAULT_SCAN) >= 0.5);
}

#[test]
fn the_low_duty_scan_is_passive_with_its_interval_and_window() {
    let (mut host, _, mut env) = keyboard();
    let peer = find_hid_with(&mut host, &mut env, &plain(), LOW_POWER_SCAN).unwrap();
    assert!(peer.is_some(), "an advertising keyboard is still found");
    let set = air(&mut host).commands.iter().find(|c| c[..2] == [0x0b, 0x20]).unwrap().clone();
    assert_eq!(set[3], 0x00, "passive: nothing of ours goes on the air");
    assert_eq!(u16::from_le_bytes([set[4], set[5]]), 0x0800, "interval 1.28 s");
    assert_eq!(u16::from_le_bytes([set[6], set[7]]), 0x0030, "window 30 ms");
}

/// LE commands (OGF 0x08) that set up, fill or turn on advertising, legacy
/// and extended, periodic included.
fn advertises(c: &[u8]) -> bool {
    let op = u16::from_le_bytes([c[0], c[1]]);
    let (ogf, ocf) = (op >> 10, op & 0x03ff);
    ogf == 0x08 && matches!(ocf, 0x0006 | 0x0008..=0x000a | 0x0036..=0x0040)
}

#[test]
fn no_look_and_no_link_ever_advertises() {
    // A low-battery look on one controller, a whole link on another:
    // heard, paired, used, lost.
    let (mut look, _, mut env) = keyboard();
    find_hid_with(&mut look, &mut env, &plain(), LOW_POWER_SCAN).unwrap();
    let (mut host, ours, mut env) = keyboard();
    air(&mut host).script.push_back(Act::Drop(0x13));
    link(&mut host, &ours, &mut env).unwrap();
    let mut sent = air(&mut look).commands.clone();
    sent.extend(air(&mut host).commands.iter().cloned());
    assert!(sent.len() > 10, "a whole link was run: {} commands", sent.len());
    let adv: Vec<_> = sent.iter().filter(|c| advertises(c)).collect();
    assert!(adv.is_empty(), "advertising commands sent: {adv:02x?}");
}
