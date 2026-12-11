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
//! The sessions and requests the bench programs open: deterministic wave
//! sessions with seed 0, asking greedily.

use tide_abi::{KvBits, Mode, Priority};
use tide_engine::engine::{SessionSpec, Submission};

pub fn session(bits: KvBits, prefix: [u8; 32], draft_k: u32) -> SessionSpec {
    SessionSpec {
        priority: Priority::Wave,
        mode: Mode::Deterministic,
        seed: 0,
        kv_bits: bits,
        prefix,
        draft_k,
    }
}

pub fn greedy(input: &[u32], max_new: u32) -> Submission<'_> {
    Submission { input, stop: &[], max_new, temperature_16: 0, top_k: 0, top_p_16: 1 << 16 }
}
