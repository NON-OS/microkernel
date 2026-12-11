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

//! Sealed::from_log over many mutated logs, from a fixed seed: it never
//! panics, and every log it accepts is exactly the encoding of what it read,
//! so one log has one reading and a juror and an observer cannot disagree.

use nonos_nox_work::abi::{encode, Arg};
use nonos_nox_work::{Sealed, SEALED_TOPIC};

const ROUNDS: u32 = 20_000;

/// xorshift64, fixed seed: the same mutations on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn encoded(jurors: &[[u8; 32]; 5], keys: &[[u8; 32]; 5], wraps: &[Vec<u8>; 5]) -> Vec<u8> {
    let refs: [&[u8]; 5] = core::array::from_fn(|i| wraps[i].as_slice());
    let args: Vec<Arg> =
        jurors.iter().chain(keys).map(|w| Arg::Word(*w)).chain([Arg::BytesN(&refs)]).collect();
    encode([0; 4], &args)[4..].to_vec()
}

fn valid(r: &mut Rng) -> Vec<u8> {
    let jurors: [[u8; 32]; 5] = core::array::from_fn(|_| [r.next() as u8; 32]);
    let keys: [[u8; 32]; 5] = core::array::from_fn(|_| [r.next() as u8; 32]);
    let wraps: [Vec<u8>; 5] =
        core::array::from_fn(
            |_| if r.below(4) == 0 { Vec::new() } else { vec![r.next() as u8; 80] },
        );
    encoded(&jurors, &keys, &wraps)
}

#[test]
fn a_mutated_log_never_panics_and_what_it_accepts_is_canonical() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let topics = [SEALED_TOPIC, [1; 32], [2; 32]];
    let (mut accepted, mut refused) = (0u32, 0u32);
    for _ in 0..ROUNDS {
        let mut d = valid(&mut r);
        for _ in 0..1 + r.below(3) {
            if d.len() < 32 {
                d.extend(core::iter::repeat_n(r.next() as u8, 1 + r.below(64)));
                continue;
            }
            match r.below(4) {
                0 => {
                    let at = r.below(d.len());
                    d[at] ^= 1 << r.below(8);
                }
                1 => d.truncate(r.below(d.len() + 1)),
                2 => d.extend(core::iter::repeat_n(r.next() as u8, 1 + r.below(64))),
                _ => {
                    let at = 32 * r.below(d.len() / 32) + 31;
                    d[at] = r.next() as u8;
                }
            }
        }
        match Sealed::from_log(&topics, &d) {
            Some(s) => {
                assert_eq!(encoded(&s.jurors, &s.keys, &s.wraps), d, "accepted, so canonical");
                accepted += 1;
            }
            None => refused += 1,
        }
    }
    assert!(
        accepted > 0 && refused > 0,
        "both ways exercised: {accepted} accepted, {refused} refused"
    );
}
