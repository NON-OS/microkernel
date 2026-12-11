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

//! Random sequences of every call the core takes for threads (walk_ops.rs):
//! make, send and call with and without a capability, receive, reply, poll,
//! give up, signal, wait, the table steps, and threads and whole processes
//! ending and new ones taking their pids. After every step the state must
//! be whole (invariants.rs). 2,000 seeds of 400 steps.

use super::invariants::broken;
use super::walk_ops::{step, world, Pick};

struct Rng(u64);
impl Pick for Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

#[test]
fn random_sequences_keep_the_state_whole() {
    for seed in 1..=2_000u64 {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut w = world();
        for n in 0..400 {
            step(&mut w, &mut r);
            let bad = broken(&w.h);
            assert!(bad.is_empty(), "seed {seed}, step {n}: {bad:?}");
        }
    }
}
