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

//! Any bytes as a USB HID interface's report descriptor, then as a boot
//! mouse report. The walk never panics; in a layout it accepts, every bit,
//! field and slot array it places ends inside the body of the longest
//! report, a variable field is 1 to 32 bits and an array 1 to 6 slots of
//! 1 to 16 bits; the boot mouse reader takes any report. A field's logical
//! range is the device's own and may run backwards: an absolute pointer is
//! read only when both its ranges go upward.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_hid_decode::mouse_report::mouse_event;
use nonos_hid_decode::report::{parse, Field, Layout, NONE};

/// A position and width in bits, checked against the body's bits.
fn inside(at: u16, bits: u32, body: u32) {
    if at != NONE {
        assert!(u32::from(at) + bits <= body, "{at} + {bits} past {body}");
    }
}

fn field(f: Option<Field>, body: u32) {
    if let Some(f) = f {
        assert!((1..=32).contains(&f.size));
        inside(f.at, u32::from(f.size), body);
    }
}

fn check(l: &Layout) {
    let body = (u32::from(l.longest).saturating_sub(u32::from(l.ids))) * 8;
    let slots = l
        .keys
        .and_then(|k| k.slots)
        .into_iter()
        .chain(l.media.iter().flatten().filter_map(|m| m.slots));
    for s in slots {
        assert!((1..=16).contains(&s.size) && (1..=6).contains(&s.count));
        inside(s.at, u32::from(s.size) * u32::from(s.count), body);
    }
    if let Some(k) = l.keys {
        k.mods.iter().for_each(|&b| inside(b, 1, body));
    }
    for m in l.media.iter().flatten() {
        m.bits.iter().for_each(|&b| inside(b, 1, body));
    }
    if let Some(p) = l.pointer {
        p.buttons.iter().chain([&p.tip, &p.range]).for_each(|&b| inside(b, 1, body));
        [p.x, p.y, p.wheel].into_iter().for_each(|f| field(f, body));
        if let (true, Some(x), Some(y)) = (p.usable(), p.x, p.y) {
            assert!(x.relative || (x.min < x.max && y.min < y.max));
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((len, rest)) = data.split_first_chunk::<2>() else { return };
    let (desc, report) = rest.split_at((u16::from_le_bytes(*len) as usize).min(rest.len()));
    if let Ok(l) = parse(desc) {
        check(&l);
    }
    let _ = mouse_event(report, 0);
});
