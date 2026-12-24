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

//! Any bytes as an AML block: the device scan's `_HID` and `_CRS` readers
//! never panic, each `_HID` is an expanded EISAID or a string with no gap,
//! and each device's `_CRS` lies inside its body, its body inside the block.

#![no_main]

use acpi_aml_proofs::arch::x86_64::acpi::aml::device_scopes;
use libfuzzer_sys::fuzz_target;

fn inside(inner: &[u8], outer: &[u8]) -> bool {
    let (i, o) = (inner.as_ptr() as usize, outer.as_ptr() as usize);
    i >= o && i + inner.len() <= o + outer.len()
}

fn eisaid(hid: &[u8; 8]) -> bool {
    hid[..3].iter().all(|c| (b'@'..=b'_').contains(c))
        && hid[3..7].iter().all(|c| matches!(c, b'0'..=b'9' | b'A'..=b'F'))
        && hid[7] == 0
}

fn string(hid: &[u8; 8]) -> bool {
    let n = hid.iter().position(|c| *c == 0).unwrap_or(8);
    n > 0 && hid[n..].iter().all(|c| *c == 0)
}

fuzz_target!(|data: &[u8]| {
    for s in device_scopes(data) {
        assert!(eisaid(&s.hid) || string(&s.hid), "_HID {:?}", s.hid);
        assert!(inside(s.body, data), "a body outside the block");
        if let Some(crs) = s.crs {
            assert!(inside(crs, s.body), "a _CRS outside its device");
        }
    }
});
