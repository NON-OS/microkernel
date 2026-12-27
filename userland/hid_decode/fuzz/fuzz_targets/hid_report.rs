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

//! Any bytes as what a HID device sends: its report descriptor, a boot
//! keyboard report and a boot mouse report. None panics. A layout the
//! descriptor walk keeps has every field and bit it names inside the longest
//! input report it measured, a Caps Lock light lies inside its output report
//! and its report lights that bit alone, and the same descriptor always walks
//! to the same layout. A boot keyboard report is exactly eight bytes, and a mouse event keeps only
//! the five button bits.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_hid_decode::boot_report::BootReport;
use nonos_hid_decode::mouse_report::{mouse_event, MOUSE_BUTTONS};
use nonos_hid_decode::report::{parse, Field, Layout, LEDS_REPORT_MAX, NONE};
use nonos_hid_decode::KEY_REPORT_LEN;

/// A bit the layout names, from its first to one past its last, and the
/// bits of the longest report.
fn within(end: u32, l: &Layout) -> bool {
    end <= u32::from(l.longest) * 8
}

fn field(f: Option<Field>, l: &Layout) {
    if let Some(f) = f {
        assert!(within(u32::from(f.at) + u32::from(f.size), l), "a field past its report");
    }
}

fn bit(at: u16, l: &Layout) {
    if at != NONE {
        assert!(within(u32::from(at) + 1, l), "a bit past its report");
    }
}

fn layout(l: &Layout) {
    if let Some(k) = l.keys {
        k.mods.iter().for_each(|&b| bit(b, l));
        if let Some(s) = k.slots {
            let end = u32::from(s.at) + u32::from(s.size) * u32::from(s.count);
            assert!(within(end, l), "key slots past their report");
        }
    }
    for m in l.media.iter().flatten() {
        m.bits.iter().for_each(|&b| bit(b, l));
    }
    if let Some(p) = l.pointer {
        p.buttons.iter().for_each(|&b| bit(b, l));
        [p.x, p.y, p.wheel].into_iter().for_each(|f| field(f, l));
    }
    if let Some(leds) = l.leds {
        assert!(u32::from(leds.caps) < u32::from(leds.len) * 8, "the light past its report");
        for caps in [false, true] {
            let Some((bytes, n)) = leds.report(l.ids, caps) else { continue };
            assert!(n <= LEDS_REPORT_MAX, "a light report past what is sent");
            let (head, body) = bytes[..n].split_at(usize::from(l.ids));
            assert!(head.iter().all(|&id| id == leds.id), "the light under another report");
            let lit: u32 = body.iter().map(|b| b.count_ones()).sum();
            assert_eq!(lit, u32::from(caps), "the light report lights more than Caps Lock");
        }
    }
}

fuzz_target!(|data: &[u8]| {
    if let Ok(l) = parse(data) {
        layout(&l);
        assert_eq!(parse(data).ok(), Some(l), "the same descriptor walked to two layouts");
    }
    if let Some(r) = BootReport::parse(data) {
        assert_eq!(data.len(), KEY_REPORT_LEN);
        assert_eq!(r.keys[..], data[2..8]);
    }
    let previous = data.first().copied().unwrap_or(0) & MOUSE_BUTTONS;
    if let Some(e) = mouse_event(data.get(1..).unwrap_or_default(), previous) {
        assert_eq!(e.buttons & !MOUSE_BUTTONS, 0);
    }
});
