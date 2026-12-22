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

//! `Puzzle::step`: up to a budget of hashing on the current Equi-X
//! instance, its solutions checked against the effort when it finishes,
//! and the nonce stepped on when none counts.

use nonos_equix::{HashX, Solution, MAX_SOLS};

use super::super::solution::{meets, PowSolution};
use super::{Puzzle, EFFORT_AT, NONCE_AT};

impl Puzzle {
    /// Hashes up to `budget` more indices of the current instance, and when
    /// that finishes the instance, checks its solutions. A solution that meets
    /// the effort is returned; otherwise the next nonce is set up for the
    /// next call.
    pub fn step(&mut self, budget: u32) -> Option<PowSolution> {
        if self.hashx.is_none() {
            match HashX::new(&self.challenge) {
                Some(hashx) => {
                    self.hashx = Some(hashx);
                    self.solver.start();
                }
                // About one challenge in ten thousand selects a program that
                // fails the uniformity rules. It has no solutions; the
                // reference counts it as a solve and moves on.
                None => {
                    self.next_nonce();
                    return None;
                }
            }
        }
        let hashx = self.hashx.as_ref()?;
        if !self.solver.hash_some(hashx, budget) {
            return None;
        }
        let mut found = [Solution::default(); MAX_SOLS];
        let count = self.solver.finish(&mut found);
        for solution in found.iter().take(count) {
            let bytes = solution.to_bytes();
            if meets(&self.challenge, &bytes, self.effort) {
                let mut nonce = [0u8; 16];
                nonce.copy_from_slice(&self.challenge[NONCE_AT..EFFORT_AT]);
                return Some(PowSolution {
                    nonce,
                    effort: self.effort,
                    seed_head: self.seed_head,
                    solution: bytes,
                });
            }
        }
        self.next_nonce();
        None
    }

    fn next_nonce(&mut self) {
        self.solves = self.solves.saturating_add(1);
        self.hashx = None;
        for byte in self.challenge[NONCE_AT..EFFORT_AT].iter_mut() {
            *byte = byte.wrapping_add(1);
            if *byte != 0 {
                break;
            }
        }
    }
}
