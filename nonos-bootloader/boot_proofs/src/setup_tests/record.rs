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

//! The record handed to the kernel: every value survives the trip, and
//! nothing outside the table does.

use super::Bytes;
use crate::handoff::types::setup::*;

#[test]
fn the_kernel_and_the_loader_hold_the_same_file() {
    let loader = include_str!("../../../src/handoff/types/setup.rs");
    assert_eq!(loader, include_str!("../../../../src/boot/handoff/types/setup.rs"));
}

#[test]
fn every_value_in_range_survives_and_the_next_one_does_not() {
    for slot in 0..CHOICES {
        for v in 0..LIMITS[slot] {
            let mut c = DEFAULTS;
            assert!(c.set(slot, v));
            assert_eq!(Choices::decode(&c.encode()), Ok(c));
            assert_eq!(c.get(slot), v);
        }
        let mut c = DEFAULTS;
        assert!(!c.set(slot, LIMITS[slot]));
        assert_eq!(c, DEFAULTS);
        let mut raw = DEFAULTS.encode();
        raw[8 + slot] = LIMITS[slot];
        assert_eq!(Choices::decode(&raw), Err(Refused::Value), "slot {slot}");
    }
    let mut c = DEFAULTS;
    assert!(!c.set(CHOICES, 0));
}

#[test]
fn a_header_that_differs_in_one_byte_is_refused_for_what_it_is() {
    let good = DEFAULTS.encode();
    for at in 0..8 {
        for flip in 1..=255u8 {
            let mut raw = good;
            raw[at] ^= flip;
            let want = [Refused::Magic, Refused::Magic, Refused::Version, Refused::Length][at / 2];
            assert_eq!(Choices::decode(&raw), Err(want), "byte {at}");
        }
    }
    for n in 0..SETUP_LEN {
        assert_eq!(Choices::decode(&good[..n]), Err(Refused::Length));
    }
    let mut long = good.to_vec();
    long.push(0);
    assert_eq!(Choices::decode(&long), Err(Refused::Length));
}

#[test]
fn what_decodes_is_what_encodes() {
    let mut b = Bytes(7);
    for _ in 0..200_000 {
        let mut raw = DEFAULTS.encode();
        for _ in 0..1 + b.next() % 3 {
            raw[b.next() as usize % SETUP_LEN] = b.next() % 6;
        }
        if let Ok(c) = Choices::decode(&raw) {
            assert_eq!(c.encode(), raw);
            assert!(c.bytes().iter().zip(LIMITS).all(|(v, l)| *v < l));
        }
    }
}

#[test]
fn the_defaults_have_no_network_and_turn_nothing_else_off() {
    let d = DEFAULTS;
    assert!(!d.network() && !d.wifi());
    assert!(!d.hardened() && !d.keeps_nothing());
    assert!(d.usb_disks() && d.sound() && d.camera() && d.bluetooth() && d.serial());
    assert_eq!(d.cores(64), 64);
}

#[test]
fn each_choice_reads_as_its_value() {
    let with = |slot, v| {
        let mut c = DEFAULTS;
        assert!(c.set(slot, v));
        c
    };
    assert!(with(POLICY, 1).hardened() && with(STORAGE, 1).keeps_nothing());
    assert!(!with(USB_DISKS, 1).usb_disks() && !with(SOUND, 1).sound());
    assert!(!with(CAMERA, 1).camera() && !with(BLUETOOTH, 1).bluetooth());
    assert!(!with(SERIAL, 1).serial());
    let wired = with(NETWORK, NETWORK_WIRED);
    assert!(wired.network() && !wired.wifi());
    assert!(with(NETWORK, NETWORK_ON).wifi());
    for (v, n) in [(1, 1), (2, 2), (3, 4), (4, 8)] {
        assert_eq!(with(CORES, v).cores(64), n);
        assert_eq!(with(CORES, v).cores(3), n.min(3));
    }
}
