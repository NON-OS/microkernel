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

//! A laptop with two batteries on one embedded controller: BAT0 fixed in,
//! BAT1 in a bay it can be taken out of (_STA from the bay bit, as
//! `laptop::removable`), each with its own _BST and _BIX read from its own
//! registers, and one adapter. Every value is a register the test sets.

use crate::enc::*;
use crate::rig::Rig;

/// The EC's bytes: BAT0's state, then the adapter (bit 0) and BAT1-in
/// (bit 3) byte, then BAT0's 16-bit rate, remaining, last full, design and
/// voltage; BAT1's state and the same five words from 0x50.
pub const B0: u64 = 0x40;
pub const BITS: u64 = 0x41;
pub const B1: u64 = 0x50;
/// From a battery's state byte: rate, remaining, last full, design, volts.
pub const RATE: u64 = 2;
pub const LEFT: u64 = 4;
pub const FULL: u64 = 6;
pub const DESIGN: u64 = 8;
pub const VOLTS: u64 = 10;
pub const AC: u8 = 0b0001;
pub const BAT1_IN: u8 = 0b1000;

/// Store(field, Index(pkg, i)).
fn put(pkg: &str, i: u64, value: &[u8]) -> Vec<u8> {
    store(value, &e(0x88, &[&name(pkg), &int(i), &[0]]))
}

/// One battery reading the registers named `n` ("B0", "B1"): _STA from
/// `sta`, a _BST of state, rate, remaining and voltage, a _BIX of design,
/// last full and design voltage in mAh.
fn battery(n: &str, sta: &[u8]) -> Vec<u8> {
    let r = |w: &str| name(&format!("{n}{w}"));
    let mut bix: Vec<Vec<u8>> = (0..16).map(|_| int(0)).collect();
    bix.extend([format!("BAT-{n}").as_str(), "0001", "LION", "NONOS"].map(string));
    let (b, x) = ("PBST", "PBIX");
    let bst = [put(b, 0, &r("ST")), put(b, 1, &r("RR")), put(b, 2, &r("RC"))];
    let bst = cat(&[&bst.concat(), &put(b, 3, &r("DV")), &ret(&name(b))]);
    let fill = [put(x, 1, &int(1)), put(x, 2, &r("DC")), put(x, 3, &r("FC"))];
    let bix_m = cat(&[&fill.concat(), &put(x, 5, &r("DV")), &ret(&name(x))]);
    cat(&[
        &name_obj("_HID", &int(0x0A0C_D041)),
        &method("_STA", 0, sta),
        &name_obj(b, &package(4, &[int(0), int(0), int(0), int(0)])),
        &name_obj(x, &package(20, &bix)),
        &method("_BST", 0, &bst),
        &method("_BIX", 0, &bix_m),
    ])
}

pub fn two_battery_tables() -> Vec<u8> {
    let words = |n: &str| ["RR", "RC", "FC", "DC", "DV"].map(|w| unit(&format!("{n}{w}"), 16));
    let units = [
        vec![skip(0x40 * 8), unit("B0ST", 8)],
        vec![unit("ADPS", 1), skip(2), unit("B1IN", 1), skip(4)],
        words("B0").to_vec(),
        vec![skip((0x50 - 0x4C) * 8), unit("B1ST", 8), skip(8)],
        words("B1").to_vec(),
    ]
    .concat();
    let ec = cat(&[
        &name_obj("_HID", &int(0x090C_D041)),
        &region("ERAM", 3, 0, 0xFF),
        &field("ERAM", 0x11, &units),
    ]);
    let bat0 = battery("B0", &ret(&int(0x1F)));
    let bay = cat(&[&if_(&name("B1IN"), &ret(&int(0x1F))), &ret(&int(0x0F))]);
    let bat1 = battery("B1", &bay);
    let ac =
        cat(&[&name_obj("_HID", &string("ACPI0003")), &method("_PSR", 0, &ret(&name("ADPS")))]);
    let ec = cat(&[&ec, &device("BAT0", &bat0), &device("BAT1", &bat1), &device("ADP1", &ac)]);
    device("\\_SB.LPCB", &device("EC0", &ec))
}

/// A battery's six registers from its state byte at `at`.
pub fn set_battery(r: &mut Rig, at: u64, state: u8, words: [u16; 5]) {
    r.probe.bytes.insert((3, at), state);
    for (k, w) in [RATE, LEFT, FULL, DESIGN, VOLTS].into_iter().zip(words) {
        r.probe.bytes.insert((3, at + k), w as u8);
        r.probe.bytes.insert((3, at + k + 1), (w >> 8) as u8);
    }
}

pub fn set_bits(r: &mut Rig, bits: u8) {
    r.probe.bytes.insert((3, BITS), bits);
}

pub fn two_battery_laptop() -> Rig {
    Rig::new(&two_battery_tables()).connected()
}
