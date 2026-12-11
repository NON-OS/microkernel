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
//! A request: what it asked for, what it has produced, and once finished
//! its receipt.

use crate::sample::Sampling;
use alloc::vec::Vec;
use tide_abi::{token_digest, EndState, Receipt};

pub struct Request {
    pub id: u64,
    pub max_new: u32,
    pub stop: Vec<u32>,
    pub sampling: Sampling,
    pub produced: Vec<u32>,
    /// Produced tokens already handed to poll.
    pub delivered: usize,
    pub state: EndState,
    /// The length of the context before the input of this request.
    pub start_position: u64,
    pub n_input: u32,
    /// SHA-256 of the whole context with the input, as the receipt names it.
    pub input_sha256: [u8; 32],
    /// The wave that produced the latest token.
    pub last_wave: u64,
    /// Its memo key, kept with its answer when it ends; none outside
    /// deterministic mode.
    pub memo: Option<[u8; 32]>,
}

impl Request {
    pub fn running(&self) -> bool {
        self.state == EndState::Running
    }

    /// The receipt, from the fields only this request and its session set.
    pub fn receipt(&self, base: &Receipt) -> Receipt {
        Receipt {
            output_sha256: token_digest(self.produced.iter().copied()),
            input_sha256: self.input_sha256,
            seed: self.sampling.seed,
            temperature_16: self.sampling.temperature_16,
            top_k: self.sampling.top_k,
            top_p_16: self.sampling.top_p_16,
            n_input: self.n_input,
            n_output: self.produced.len() as u32,
            start_position: self.start_position,
            end_state: self.state,
            ..*base
        }
    }
}
