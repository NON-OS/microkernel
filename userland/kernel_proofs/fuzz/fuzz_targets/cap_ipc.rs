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

//! Any sequence of the calls the capability core takes for threads, through
//! the code of the core mounted unchanged (src/capabilities/core): making
//! endpoints and notifications; send and call with and without a capability;
//! receive with and without a landing slot; reply, poll, give up, signal,
//! wait; copy, move, delete and revoke; threads leaving, processes ending
//! and new ones at their pids, and stale joins. After every step the state
//! is whole (kernel_proofs cap_core/invariants.rs): queues well formed, no
//! thread blocked through an empty slot, every owed reply waited for, every
//! thread acting on the table of its own process, every capability naming a live
//! object. The steps are kernel_proofs' random walk (cap_core/walk_ops.rs),
//! each choice taken from the input.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

// The re-exports of the core, used by the kernel and not all by this run.
#[allow(dead_code, unused_imports)]
#[path = "../../../../src/capabilities/core/mod.rs"]
mod core_rule;
#[path = "../../src/cap_core/index_inv.rs"]
mod index_inv;
#[path = "../../src/cap_core/invariants.rs"]
mod invariants;
#[path = "../../src/cap_core/walk_ops.rs"]
mod walk_ops;
use walk_ops::{step, world, Pick};

/// Choices from the input, a byte each; the run ends when they do.
struct Bytes<'a>(&'a [u8]);

impl Pick for Bytes<'_> {
    fn next(&mut self, n: usize) -> usize {
        match self.0.split_first() {
            Some((&b, rest)) => {
                self.0 = rest;
                usize::from(b) % n.max(1)
            }
            None => 0,
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let mut w = world();
    let mut b = Bytes(data);
    let mut n = 0;
    while !b.0.is_empty() && n < 1024 {
        step(&mut w, &mut b);
        let bad = invariants::broken(&w.h);
        assert!(bad.is_empty(), "step {n}: {bad:?}");
        n += 1;
    }
});
