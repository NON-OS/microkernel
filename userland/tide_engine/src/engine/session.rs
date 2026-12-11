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
//! A session: one agent context and cache, and its request if it has one.

use super::copy::Sources;
use super::Request;
use alloc::vec::Vec;
use tide_abi::{KvBits, Mode, Priority};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionSpec {
    pub priority: Priority,
    pub mode: Mode,
    pub seed: u64,
    pub kv_bits: KvBits,
    /// A shared prefix id, or all zero for none.
    pub prefix: [u8; 32],
    /// Tokens the draft model proposes per wave; 0 for none.
    pub draft_k: u32,
}

/// What the draft model holds for a session: how much of the context its
/// cache has, and the tokens it proposed for the coming wave.
#[derive(Default)]
pub struct Draft {
    pub cached: usize,
    pub proposed: Vec<u32>,
}

pub struct Session {
    pub id: u64,
    pub spec: SessionSpec,
    /// The index of its cache in the engine.
    pub slot: usize,
    /// Every token of the context, those in the cache first.
    pub context: Vec<u32>,
    /// How many of `context` the cache holds; the rest ride the next wave.
    pub cached: usize,
    pub request: Option<Request>,
    pub draft: Draft,
    /// Granted spans it copies drafts from (`copy`).
    pub sources: Sources,
    /// Its cache is in the vault and it rides no wave until it wakes.
    pub asleep: bool,
}

impl Session {
    /// Tokens the next wave must write to the cache.
    pub fn uncached(&self) -> &[u32] {
        &self.context[self.cached..]
    }

    /// Whether the session has work for a wave: a running request, and
    /// its cache in memory.
    pub fn busy(&self) -> bool {
        !self.asleep && self.request.as_ref().is_some_and(|r| r.running())
    }
}
