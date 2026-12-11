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
//! The receipt of a finished request, and the digest that seals it.

use crate::{CpuClass, EndState, KvBits, Mode};
use nonos_hash::sha256;

pub const RECEIPT_FORMAT: u32 = 1;

/// Every field the tokens of a request depend on, and nothing that varies from
/// run to run: no time, no wave numbers, no neighbours in a wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub mode: Mode,
    pub cpu_class: CpuClass,
    pub engine_version: u32,
    pub model_sha256: [u8; 32],
    pub fitted_sha256: [u8; 32],
    pub adapter_sha256: [u8; 32],
    pub draft_sha256: [u8; 32],
    pub prefix: [u8; 32],
    pub input_sha256: [u8; 32],
    pub output_sha256: [u8; 32],
    pub seed: u64,
    pub temperature_16: u32,
    pub top_k: u32,
    pub top_p_16: u32,
    pub kv_bits: KvBits,
    pub n_input: u32,
    pub n_output: u32,
    pub start_position: u64,
    pub end_state: EndState,
    pub draft_k: u32,
}

impl Receipt {
    pub const SIZE: usize = 320;
    /// The bytes the digest covers: all of them before it.
    pub const SEALED: usize = 288;

    /// The bytes of the receipt with its digest.
    pub fn sealed(&self) -> [u8; Receipt::SIZE] {
        let mut out = [0; Receipt::SIZE];
        self.fill(&mut out[..Receipt::SEALED]);
        let digest = sha256(&out[..Receipt::SEALED]);
        out[Receipt::SEALED..].copy_from_slice(&digest);
        out
    }

    pub fn digest(&self) -> [u8; 32] {
        let mut out = [0; Receipt::SEALED];
        self.fill(&mut out);
        sha256(&out)
    }
}
