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

//! Any bytes as a receive buffer the MT7921 writes, at any antenna mask,
//! through the driver's own source mounted by mt7921_proofs: a frame the
//! descriptor walk takes ends exactly at the buffer's end, starts past the
//! six fixed words and is at least ten bytes, and its signal is below zero.

#![no_main]

use libfuzzer_sys::fuzz_target;
use mt7921_proofs::mac::rxd::parse;

fuzz_target!(|data: &[u8]| {
    let Some((&antennas, b)) = data.split_first() else { return };
    let Some(f) = parse(b, antennas) else { return };
    assert_eq!(f.start + f.len, b.len(), "the frame ends at the buffer's end");
    assert!(f.start >= 24 && f.len >= 10, "past the fixed words, and a whole header");
    assert!(f.rssi < 0, "a signal is in dBm below zero");
});
