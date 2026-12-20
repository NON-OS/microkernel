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

//! Any bytes as a FADT and as a MADT handed over by firmware, through the
//! kernel's own decoders, mounted here by path as the kernel builds them. A
//! FADT is taken only for a FACP table of at least 36 bytes, and bytes past
//! its declared length change nothing it reports. Every MADT structure the
//! walk hands out carries its own length, follows the one before it from
//! byte 44, ends inside the declared table, and the walk stops at its cap.

#![no_main]

#[path = "../../../../src/arch/x86_64/acpi/hw/fadt_decode.rs"]
mod fadt_decode;
#[path = "../../../../src/arch/x86_64/acpi/hw/gas.rs"]
mod gas;
#[path = "../../../../src/arch/x86_64/acpi/parser/madt/walk.rs"]
mod madt_walk;

use libfuzzer_sys::fuzz_target;

fn declared(t: &[u8]) -> usize {
    t.get(4..8).map_or(0, |h| u32::from_le_bytes([h[0], h[1], h[2], h[3]]) as usize)
}

fn fadt(t: &[u8]) {
    let Some(info) = fadt_decode::decode_fadt(t) else { return };
    assert!(t.len() >= 36 && &t[..4] == b"FACP", "a FADT taken that is not one");
    let len = declared(t).min(t.len());
    let cut = fadt_decode::decode_fadt(&t[..len]).expect("a FADT cut to its length is refused");
    assert_eq!(info, cut, "bytes past the table changed the FADT");
}

fn madt(t: &[u8]) {
    let end = declared(t).min(t.len());
    let (lo, mut at, mut n) = (t.as_ptr() as usize, madt_walk::STRUCTURES_AT, 0usize);
    for s in madt_walk::structures(t) {
        assert!(s.len() >= 2 && usize::from(s[1]) == s.len(), "a structure not its own length");
        assert_eq!(s.as_ptr() as usize - lo, at, "a structure that does not follow the last");
        at += s.len();
        assert!(at <= end, "a structure past the table");
        n += 1;
    }
    assert!(n <= madt_walk::MAX_STRUCTURES);
}

fuzz_target!(|data: &[u8]| {
    fadt(data);
    // The same bytes as a FADT whatever their first four.
    if data.len() >= 4 {
        fadt(&[b"FACP", &data[4..]].concat());
    }
    madt(data);
});
