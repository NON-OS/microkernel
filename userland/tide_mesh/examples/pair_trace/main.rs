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

//! Pairing traces for formal/scripts/pair_diff.sh: both machines run
//! against each other while messages are dropped, replayed, cut, re-headed
//! or changed. Writes what they heard, as the Lean model of
//! formal/Formal/Mesh/Pair.lean reads it, to IN, and what each answered to
//! OUT: `pair_trace COUNT SEED IN OUT`.

mod trace;

use std::collections::VecDeque;

use tide_mesh::{Addr, Code, Seen, Shows, ShowsFresh, Step, Types, TypesFresh, HOPS};
use trace::{bytes, digits, Rng, Trace};

const FROM_SHOWS: Seen = Seen { from: Addr::V6(local(1)), hops: HOPS };
const FROM_TYPES: Seen = Seen { from: Addr::V6(local(2)), hops: HOPS };

const fn local(last: u8) -> [u8; 16] {
    [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, last]
}

/// One attempt; in one of four the code is typed with a digit wrong, and
/// in half of them one message in 24 is lost or changed.
fn attempt(rng: &mut Rng, seed: u64, t: &mut Trace) {
    let fresh = ShowsFresh { kem: bytes(seed, 1), code: bytes(seed, 2), nonces: bytes(seed, 3) };
    let (mut shows, hello) = Shows::new(fresh).expect("fresh bytes make a machine");
    let shown = shows.code().clone();
    let mut typed: Vec<u8> = digits(&shown).into_bytes();
    if rng.below(4) == 0 {
        let i = rng.below(8) as usize;
        typed[i] = b'0' + (typed[i] - b'0' + 1) % 10;
    }
    let typed = Code::typed(core::str::from_utf8(&typed).expect("digits")).expect("eight digits");
    let fresh = TypesFresh { kem: bytes(seed, 4), nonces: bytes(seed, 5) };
    let mut types = Types::new(typed.clone(), fresh).expect("fresh bytes make a machine");
    let (mut to_types, mut to_shows) = (VecDeque::from([hello.clone()]), VecDeque::new());
    let mut sent = vec![hello];
    let noisy = rng.below(2) == 0;
    for _ in 0..80 {
        let to_t = match (to_types.is_empty(), to_shows.is_empty()) {
            (true, true) => break,
            (false, true) => true,
            (true, false) => false,
            _ => rng.below(2) == 0,
        };
        let queue = if to_t { &mut to_types } else { &mut to_shows };
        let Some(mut msg) = queue.pop_front() else { break };
        match if noisy { rng.below(24) } else { 24 } {
            0 => continue,
            1 => msg = sent[rng.below(sent.len() as u64) as usize].clone(),
            2 if matches!(msg[0], 3 | 4) => {
                let i = 2 + rng.below(msg.len() as u64 - 2) as usize;
                msg[i] ^= 1 << rng.below(8);
            }
            3 => msg[1] = msg[1].wrapping_add(1),
            4 => msg[0] = 1 + rng.below(4) as u8,
            5 => drop(msg.pop()),
            _ => {}
        }
        let (side, said, code) = if to_t {
            t.heard('t', &msg);
            ('t', types.hear(&FROM_SHOWS, &msg), &typed)
        } else {
            t.heard('s', &msg);
            ('s', shows.hear(&FROM_TYPES, &msg), &shown)
        };
        t.answered(side, code, &said);
        if let Ok(Step { say: Some(m), .. }) = said {
            sent.push(m.clone());
            if to_t {
                to_shows.push_back(m)
            } else {
                to_types.push_back(m)
            }
        }
    }
    t.close(&digits(&shown), &digits(&typed));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, count, seed, input, output] = &args[..] else {
        panic!("usage: pair_trace COUNT SEED IN OUT");
    };
    let (count, seed): (u64, u64) = (count.parse().expect("COUNT"), seed.parse().expect("SEED"));
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut t = Trace::default();
    for n in 0..count {
        attempt(&mut rng, seed << 32 | n, &mut t);
    }
    std::fs::write(input, &t.input).expect("IN");
    std::fs::write(output, &t.output).expect("OUT");
}
