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

//! One puzzle being solved, a slice at a time.
//!
//! The challenge is "Tor hs intro v1\0" | blinded key | seed | nonce |
//! effort (big endian), 100 bytes. Each nonce gives an Equi-X instance with
//! about two solutions; a solution counts when
//! BLAKE2b-32(challenge | solution), read big endian, times the effort fits
//! in 32 bits. Otherwise the nonce steps as a little-endian counter and the
//! next instance is solved. This is hs_pow_solve's loop, cut into slices.

extern crate alloc;

use alloc::boxed::Box;

use nonos_equix::{HashX, Solver};

use super::PowParams;

/// The solving loop, a slice at a time.
#[path = "puzzle_step.rs"]
mod step;

const PREFIX: &[u8; 16] = b"Tor hs intro v1\0";
const CHALLENGE_BYTES: usize = 100;
const NONCE_AT: usize = 80;
const EFFORT_AT: usize = 96;

pub struct Puzzle {
    challenge: [u8; CHALLENGE_BYTES],
    effort: u32,
    seed_head: [u8; 4],
    /// The function for the current nonce, built when its first slice runs.
    hashx: Option<HashX>,
    solver: Box<Solver>,
    /// Equi-X instances finished so far, one per nonce tried.
    pub solves: u32,
}

impl Puzzle {
    /// A puzzle for the service with blinded key `blinded` under `params`, at
    /// `effort`, starting from `nonce`, which the caller draws at random.
    /// `None` when the solver's memory cannot be had.
    pub fn new(
        blinded: &[u8; 32],
        params: &PowParams,
        effort: u32,
        nonce: [u8; 16],
    ) -> Option<Self> {
        let mut challenge = [0u8; CHALLENGE_BYTES];
        challenge[..16].copy_from_slice(PREFIX);
        challenge[16..48].copy_from_slice(blinded);
        challenge[48..80].copy_from_slice(&params.seed);
        challenge[NONCE_AT..EFFORT_AT].copy_from_slice(&nonce);
        challenge[EFFORT_AT..].copy_from_slice(&effort.to_be_bytes());
        let mut seed_head = [0u8; 4];
        seed_head.copy_from_slice(&params.seed[..4]);
        let solver = Box::new(Solver::new()?);
        Some(Self { challenge, effort, seed_head, hashx: None, solver, solves: 0 })
    }

    pub fn effort(&self) -> u32 {
        self.effort
    }
}
