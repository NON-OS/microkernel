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

//! A stream of reports and silences through a touchscreen, a pen, QEMU's
//! tablet or a descriptor of the input's own, driven as the poll loop drives
//! it (`hid/report/device.rs`, `hid/tablet.rs`): a button goes down only
//! when up and up only when down; a tick with no report posts no button but
//! a digitizer's lift, and that not before SILENT_MS of silence; once a
//! digitizer has been unheard that long nothing it held is down; a pointer
//! that names no tip or in-range bit never times out; and when the device
//! goes, every button is up.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_libc::{reset, take_posted, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP};
use usb_proofs::descriptors::report::{parse, NONE};
use usb_proofs::hid::report::ReportDevice;
use usb_proofs::hid::tablet::SILENT_MS;

/// usb_proofs' vectors_more TOUCHSCREEN: report ID 1, Tip Switch and In
/// Range, X and Y 0 to 0xFFF.
const TOUCHSCREEN: &[u8] = &[
    0x05, 0x0d, 0x09, 0x04, 0xa1, 0x01, 0x85, 0x01, 0x09, 0x22, 0xa1, 0x02, 0x09, 0x42, 0x15, 0x00,
    0x25, 0x01, 0x75, 0x01, 0x95, 0x01, 0x81, 0x02, 0x09, 0x32, 0x81, 0x02, 0x95, 0x06, 0x81, 0x03,
    0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x26, 0xff, 0x0f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x02, 0xc0,
    0xc0,
];

/// usb_proofs' vectors_more PEN: Tip, Barrel and In Range, X and Y 0 to
/// 0x7FFF, no report ID.
const PEN: &[u8] = &[
    0x05, 0x0d, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x20, 0xa1, 0x00, 0x09, 0x42, 0x09, 0x44, 0x09, 0x32,
    0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x03, 0x81, 0x02, 0x95, 0x05, 0x81, 0x03, 0x05, 0x01,
    0x09, 0x30, 0x09, 0x31, 0x15, 0x00, 0x26, 0xff, 0x7f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x02, 0xc0,
    0xc0,
];

/// usb_proofs' vectors QEMU_TABLET: three buttons, X and Y 0 to 0x7FFF, a
/// wheel; it reports only on change.
const QEMU_TABLET: &[u8] = &[
    0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00, 0x05, 0x09, 0x19, 0x01, 0x29, 0x03,
    0x15, 0x00, 0x25, 0x01, 0x95, 0x03, 0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05, 0x81, 0x01,
    0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x15, 0x00, 0x26, 0xff, 0x7f, 0x35, 0x00, 0x46, 0xff, 0x7f,
    0x75, 0x10, 0x95, 0x02, 0x81, 0x02, 0x05, 0x01, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7f, 0x35, 0x00,
    0x45, 0x00, 0x75, 0x08, 0x95, 0x01, 0x81, 0x06, 0xc0, 0xc0,
];

/// Whether a report reaches the pointer, for a layout where that is known.
type Took = fn(&[u8]) -> bool;

/// The buttons held, by the events posted since the last look; a down of
/// one held or an up of one not held is a fault. Whether any button moved.
fn follow(held: &mut u8) -> bool {
    let mut moved = false;
    for e in take_posted() {
        let down = match e.kind {
            INPUT_KIND_BUTTON_DOWN => true,
            INPUT_KIND_BUTTON_UP => false,
            _ => continue,
        };
        assert!((1..=5).contains(&e.code), "button {}", e.code);
        let bit = 1u8 << (e.code - 1);
        assert_eq!(
            *held & bit != 0,
            !down,
            "button {} {}",
            e.code,
            if down { "down twice" } else { "up twice" }
        );
        *held ^= bit;
        moved = true;
    }
    moved
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, mut rest)) = data.split_first() else { return };
    // Which reports reach the pointer, where the model knows it exactly.
    let (desc, reach): (&[u8], Option<Took>) = match pick & 3 {
        0 => (TOUCHSCREEN, Some(|raw| raw.len() >= 6 && raw[0] == 1)),
        1 => (PEN, Some(|raw| raw.len() >= 5)),
        2 => (QEMU_TABLET, None),
        _ => {
            let n = usize::from(pick >> 2).min(rest.len());
            let (d, r) = rest.split_at(n);
            rest = r;
            (d, None)
        }
    };
    let Ok(layout) = parse(desc) else { return };
    let digitizer = layout.pointer.is_some_and(|p| p.tip != NONE || p.range != NONE);
    reset();
    let mut dev = ReportDevice::new(layout);
    let (mut held, mut now) = (0u8, 0u64);
    // The first tick after the last report, from which the silence counts:
    // after the last one the pointer took where that is known, else after
    // the last one fed, which the driver's silence is never shorter than.
    let mut quiet_from = 0u64;
    let mut fed = false;
    while let Some((&op, r)) = rest.split_first() {
        rest = r;
        if op & 0x80 == 0 {
            let n = usize::from(op & 0x0f).min(rest.len());
            let (raw, r) = rest.split_at(n);
            rest = r;
            dev.feed(raw);
            follow(&mut held);
            fed |= reach.is_none_or(|took| took(raw));
            if op & 0x40 == 0 {
                continue;
            }
        } else {
            now += u64::from(op & 0x7f) * 8;
        }
        dev.tick(now);
        if core::mem::take(&mut fed) {
            quiet_from = now;
        }
        let silent = now - quiet_from;
        if follow(&mut held) {
            assert!(digitizer && held == 0, "a tick moved a button");
            assert!(reach.is_none() || silent >= SILENT_MS, "let up after {silent} ms");
        }
        if digitizer && silent >= SILENT_MS {
            assert_eq!(held, 0, "a contact unheard for {silent} ms is still down");
        }
    }
    dev.release_all();
    follow(&mut held);
    assert_eq!(held, 0, "buttons down after the device went");
});
