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

//! The Caps Lock light of a Keyboard collection: the one-bit variable
//! Output field of LED usage Caps Lock (HID Usage Tables, LED page 0x08,
//! usage 0x02), its report ID, and how long that output report is, so the
//! driver can send the light in the keyboard's own report.

use super::input::Input;

const CAPS_LOCK: u32 = 0x0008_0002;
/// The longest output report the light is sent in, report ID byte
/// included: an output report of a few bytes, as keyboards declare.
pub const LEDS_REPORT_MAX: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leds {
    pub id: u8,
    /// The Caps Lock bit, in bits from the start of the report body.
    pub caps: u16,
    /// The output report's body in bytes, after its report ID byte.
    pub len: u16,
}

impl Leds {
    /// The output report that lights Caps Lock, or darkens it, and every
    /// other light dark: its bytes and how many, the report ID first when
    /// the interface uses report IDs. None when it would not fit
    /// LEDS_REPORT_MAX or the bit lies outside the report.
    pub fn report(&self, ids: bool, caps: bool) -> Option<([u8; LEDS_REPORT_MAX], usize)> {
        let head = usize::from(ids);
        let n = head + usize::from(self.len);
        let byte = head + usize::from(self.caps / 8);
        if n > LEDS_REPORT_MAX || byte >= n {
            return None;
        }
        let mut out = [0u8; LEDS_REPORT_MAX];
        if ids {
            out[0] = self.id;
        }
        out[byte] = u8::from(caps) << (self.caps % 8);
        Some((out, n))
    }
}

/// The Caps Lock bit of one Output item, when it is the first one seen.
pub fn take(part: &mut Option<Leds>, out: &Input) {
    if part.is_some() || !out.variable || out.g.size != 1 {
        return;
    }
    let caps = (0..out.g.count).find(|&i| out.l.usage(i) == CAPS_LOCK);
    if let Some(i) = caps {
        *part = Some(Leds { id: out.id, caps: out.field_at(i), len: 0 });
    }
}
