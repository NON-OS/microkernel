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
//! The heap a class needs (abi/engine.toml [tiers_v1]), and the room its
//! models take in it: the held models of the class, streamed windows and
//! resident caches, and a slack for the working memory of the engine taken out of
//! the reserve of the system, so the heap still fits the free memory of the class;
//! and how the agents of the class are shared among its members.

use alloc::vec::Vec;
use tide_engine::tiers::{model_mib, Class, Mode, Refusal, RESERVE_MIB};

/// The working memory of the engine beside the class models and caches:
/// a wave activations and logits, the read buffers.
pub const SLACK_MIB: u64 = 256;

const MIB: u64 = 1 << 20;

/// The heap the class needs, in bytes.
pub fn heap_bytes(class: &Class) -> Result<u64, Refusal> {
    Ok((class.need_mib()? - RESERVE_MIB + SLACK_MIB) * MIB)
}

/// The bytes of models the class keeps in its heap: held models whole and
/// streamed windows, its caches left out.
pub fn model_bytes(class: &Class) -> Result<u64, Refusal> {
    let mut sum = 0;
    for m in class.members {
        sum += match m.mode {
            Mode::Held => model_mib(m.tier).ok_or(Refusal::Unknown(m.tier))?,
            Mode::Streamed { window_mib } => window_mib,
        };
    }
    Ok(sum * MIB)
}

/// Each member share of the agents of the class: as even as can be, the first
/// members taking the rest, and every member at least one.
pub fn shares(agents: u32, members: usize) -> Vec<usize> {
    let n = members.max(1);
    let (each, rest) = (agents as usize / n, agents as usize % n);
    (0..members).map(|i| (each + usize::from(i < rest)).max(1)).collect()
}
