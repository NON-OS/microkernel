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

//! verify over a real signed record with the bytes of the input flipped into it:
//! the input is pairs of (position, mask). Any change to the record is
//! refused; the record unchanged is taken.

#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use world_record::testing::Signer;
use world_record::verify::verify;

const NOW: u64 = 1_800_000_000_000;

fn base() -> &'static Vec<u8> {
    static B: OnceLock<Vec<u8>> = OnceLock::new();
    B.get_or_init(|| Signer::new(1).listing("linux.qwenchat", 4, NOW + 3_600_000))
}

fuzz_target!(|input: &[u8]| {
    let mut b = base().clone();
    for pair in input.chunks_exact(3) {
        let at = u16::from_le_bytes([pair[0], pair[1]]) as usize % b.len();
        b[at] ^= pair[2];
    }
    let changed = b != *base();
    assert_eq!(verify(&b, NOW).is_ok(), !changed, "a changed record taken, or the record refused");
});
