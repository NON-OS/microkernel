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

//! Any bytes as a report the SPI HID driver reads when the descriptor of its
//! device could not be read, through its boot-mouse guess as it ships
//! (`input/parse_report.rs`): a sample is taken only from a report whose
//! length prefix holds at least five bytes and no more than were read, and
//! it is the buttons, X, Y and wheel after the prefix, past a report ID only
//! when one leads a body long enough to carry it.

#![no_main]

use libfuzzer_sys::fuzz_target;

// The report reader and the sample it fills, at the module paths they name
// each other by.
#[path = "../../../capsule_driver_spi_hid/src/input"]
mod input {
    pub mod parse_report;
    #[path = "../../../capsule_driver_i2c_hid/src/input/sample.rs"]
    pub mod sample;
}

fuzz_target!(|buf: &[u8]| {
    let Some(s) = input::parse_report::parse_report(buf) else { return };
    let total = usize::from(u16::from_le_bytes([buf[0], buf[1]]));
    assert!((5..=buf.len()).contains(&total), "a length prefix of {total} taken");
    let body = &buf[2..total];
    let start = usize::from(body.len() >= 4 && body[0] != 0 && body[1] & !0x1f == 0);
    assert_eq!(s.buttons, body[start] & 0x1f, "buttons");
    assert!(s.buttons & !0x1f == 0, "a button past the fifth");
    assert_eq!((s.dx, s.dy), (body[start + 1] as i8, body[start + 2] as i8), "motion");
    assert_eq!(s.wheel, body.get(start + 3).map_or(0, |&w| w as i8), "wheel");
});
