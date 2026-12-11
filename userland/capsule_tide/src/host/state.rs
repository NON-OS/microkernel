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
//! What the host keeps: the models it opened, each with its runner, and
//! the room the heap leaves for models held in memory.

use crate::vault::VolumeVault;
use alloc::boxed::Box;
use alloc::vec::Vec;
use tide_engine::engine::Runner;
use tide_engine::tiers::Class;

pub struct Opened {
    pub handle: u32,
    pub tier: &'static str,
    /// Bytes of the model held in memory; 0 for one riding the tide.
    pub held: u64,
    /// The memory its weights take: all of them held, or the largest unit
    /// riding.
    pub mib: u32,
    /// SHA-256 over the token texts of the vocabulary.
    pub vocab: [u8; 32],
    /// Its tokenizer, for the text of the gate.
    #[cfg(feature = "gate")]
    pub words: Option<agent_tokens::Vocab>,
    pub runner: Box<dyn Runner>,
}

pub struct TideHost {
    pub models: Vec<Opened>,
    pub(super) vault: VolumeVault,
    /// Bytes of models the heap may hold in memory.
    pub budget: u64,
    /// The class of the machine, which names how its models are kept.
    pub class: Option<&'static Class>,
}

impl TideHost {
    pub fn new(budget: usize, class: Option<&'static Class>) -> TideHost {
        TideHost { models: Vec::new(), vault: VolumeVault, budget: budget as u64, class }
    }

    pub(super) fn held(&self) -> u64 {
        self.models.iter().map(|m| m.held).sum()
    }

    /// The tokenizer of the open model `handle`, if its file has one.
    #[cfg(feature = "gate")]
    pub fn words(&self, handle: u32) -> Option<&agent_tokens::Vocab> {
        self.models.iter().find(|m| m.handle == handle)?.words.as_ref()
    }
}
