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

//! decode over any bytes, or a real record with the input laid over it from
//! byte 8 on (when the first byte is even), so the lengths and bodies vary
//! under a valid head. A record it takes encodes back to exactly its signed
//! part, and its lengths add up to the bytes it was given.

#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use world_record::decode::decode;
use world_record::encode::unsigned;
use world_record::layout::SIGS;
use world_record::testing::Signer;

fn base() -> &'static [Vec<u8>; 3] {
    static B: OnceLock<[Vec<u8>; 3]> = OnceLock::new();
    B.get_or_init(|| {
        let s = Signer::new(1);
        [s.hello(1, 2_000_000_000_000), s.listing("linux.a", 1, 2_000_000_000_000), s.tombstone("b", 1, 2_000_000_000_000)]
    })
}

fuzz_target!(|input: &[u8]| {
    let bytes = match input.first() {
        Some(x) if x % 2 == 0 => {
            let mut b = base()[(*x as usize / 2) % 3].clone();
            let n = input.len().min(b.len().saturating_sub(8));
            b[8..8 + n].copy_from_slice(&input[..n]);
            b
        }
        _ => input.to_vec(),
    };
    let Ok((r, signed)) = decode(&bytes) else { return };
    assert_eq!(signed + SIGS, bytes.len());
    assert_eq!(unsigned(&r), bytes[..signed], "decode and encode disagree");
});
