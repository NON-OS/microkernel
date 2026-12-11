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

/* The calldata reader of every kind, fuzzed: the encoding of each call is
 * mutated (bytes flipped or set, words zeroed or maxed, the data cut or
 * grown) and handed back to the reader. Whatever it accepts must be a
 * call whose encoding is exactly the bytes read, so no two calldatas the
 * page shows as one call exist, and nothing it reads panics. */

use super::decode::built;
use super::fixture::at;
use super::kinds::every;
use crate::intent::decode;

const ROUNDS: usize = 4_000;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn mutate(r: &mut Rng, cd: &mut Vec<u8>) {
    let n = cd.len();
    match r.below(6) {
        0 => cd[r.below(n)] ^= 1 << r.below(8),
        1 => cd[r.below(n)] = r.next() as u8,
        2 => {
            let w = 4 + 32 * r.below((n - 4) / 32);
            cd[w..w + 32].fill(if r.below(2) == 0 { 0 } else { 0xff });
        }
        3 => cd.truncate(r.below(n)),
        4 => cd.extend((0..1 + r.below(64)).map(|_| r.next() as u8)),
        _ => {
            let w = 4 + 32 * r.below((n - 4) / 32);
            cd[w + 24..w + 32].copy_from_slice(&r.next().to_be_bytes());
        }
    }
}

#[test]
fn a_mutated_call_is_refused_or_is_exactly_its_own_encoding() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let mut accepted = 0;
    for p in every() {
        for _ in 0..ROUNDS {
            let mut cd = built(&p);
            for _ in 0..1 + r.below(3) {
                if cd.len() > 4 + 32 {
                    mutate(&mut r, &mut cd);
                }
            }
            if let Some(q) = decode(p.kind(), &cd, at) {
                assert_eq!(built(&q), cd, "{p:?} read as {q:?}");
                accepted += 1;
            }
        }
    }
    assert!(accepted > 0, "some mutations land on another valid call");
}
