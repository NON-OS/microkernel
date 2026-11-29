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
//! Any body a client can send to WATCH, UNWATCH or ARM: the reads never
//! panic, and each agrees with an independent reading of the same bytes,
//! the pad included.

#![no_main]

use libfuzzer_sys::fuzz_target;
use sockets_proofs::watch::body::{arm, unwatch, watch};

fn le(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |n, &x| n << 8 | u64::from(x))
}

fuzz_target!(|data: &[u8]| {
    let want = (data.len() >= 20 && data[5..8] == [0, 0, 0])
        .then(|| (le(&data[0..4]) as u32, data[4], le(&data[8..16]), le(&data[16..20]) as u32));
    assert_eq!(watch(data), want);
    assert_eq!(unwatch(data), data.get(..4).map(|b| le(b) as u32));
    assert_eq!(arm(data), data.get(..8).map(le));
});
