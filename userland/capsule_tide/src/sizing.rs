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
//! the reserve of the system, so the heap still fits the free memory of the class.

use tide_engine::catalogue::MODELS;
use tide_engine::gguf::Gguf;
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

/// The bytes the held models of the class take as a host lays them, each
/// part at its `Gguf::part_starts` and each model in whole pages: the room
/// heap_back.rs keeps for their weights. Inside `model_bytes`, so inside
/// the heap of the class.
pub fn held_bytes(class: &Class) -> Result<u64, Refusal> {
    let mut sum = 0;
    for m in class.members.iter().filter(|m| m.mode == Mode::Held) {
        let lens: alloc::vec::Vec<u64> =
            MODELS.iter().filter(|e| e.tier == m.tier).map(|e| e.bytes).collect();
        let (Some(&start), Some(&len)) = (Gguf::part_starts(&lens).last(), lens.last()) else {
            return Err(Refusal::Unknown(m.tier));
        };
        sum += (start + len).next_multiple_of(PAGE);
    }
    Ok(sum)
}

const PAGE: u64 = 4096;

/// The bytes of heap backed once the disk is read: the heap of the class
/// whose models it carries, inside the one reserved, and none when it
/// carries no class, as models then ride the tide and need no held room.
pub fn to_back(carried: Option<u64>, reserved: u64) -> Option<u64> {
    carried.map(|heap| heap.min(reserved))
}
