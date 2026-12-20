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

//! Any bytes as a device's report descriptor, then as reports. The first
//! two bytes, little-endian, split the input: that many bytes of
//! descriptor, the rest a report.
//! Neither descriptor walk panics; every field a layout places is at most
//! 32 bits and ends inside the longest report a layout may use; a touch
//! decoded from the report stays inside its logical range; the mouse
//! decoder takes the report without panic.

#![no_main]

use i2c_hid_proofs::hid::{
    decode_mouse, decode_touch, parse_mouse_layout, parse_report_descriptor,
};
use i2c_hid_proofs::hid::{MouseLayout, TouchLayout};
use libfuzzer_sys::fuzz_target;

/// Linux's 16 KiB report buffer, in bits (parse/limits.rs).
const REPORT_BITS: u64 = 16384 * 8;

fn fields(t: &TouchLayout, m: &MouseLayout) -> [(u32, u32); 14] {
    let f = [t.x, t.y, t.tip, t.contact_count, t.contact_id, t.button, t.confidence];
    let g = [t.input_mode, t.surface_switch, t.button_switch, m.x, m.y, m.wheel, m.buttons];
    let mut out = [(0, 0); 14];
    for (o, f) in out.iter_mut().zip(f.iter().chain(g.iter())) {
        *o = (f.bit_offset, f.bit_size);
    }
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((len, rest)) = data.split_first_chunk::<2>() else { return };
    let (desc, frame) = rest.split_at((u16::from_le_bytes(*len) as usize).min(rest.len()));
    let (t, m) = (parse_report_descriptor(desc), parse_mouse_layout(desc));
    for (at, size) in fields(&t, &m) {
        assert!(size <= 32);
        assert!(u64::from(at) + u64::from(size) <= REPORT_BITS);
    }
    if let Some(s) = decode_touch(frame, &t) {
        assert!(s.x <= s.x_max.max(0) as u32);
        assert!(s.y <= s.y_max.max(0) as u32);
    }
    let _ = decode_mouse(frame, &m);
});
