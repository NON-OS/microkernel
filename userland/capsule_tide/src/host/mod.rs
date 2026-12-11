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
//! The host of the engine service in the capsule: models opened from the data
//! volume and kept with their runners, the vault, the clock and the log.

mod fit;
mod keep;
mod open;

use crate::vault::VolumeVault;
use alloc::boxed::Box;
use alloc::vec::Vec;
use tide_abi::{ModelInfo, OpenModel};
use tide_engine::engine::{Engine, Runner, Vault};
use tide_engine::service::Host;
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
    vault: VolumeVault,
    /// Bytes of models the heap may hold in memory.
    pub budget: u64,
    /// The class of the machine, which names how its models are kept.
    pub class: Option<&'static Class>,
}

impl TideHost {
    pub fn new(budget: usize, class: Option<&'static Class>) -> TideHost {
        TideHost { models: Vec::new(), vault: VolumeVault, budget: budget as u64, class }
    }

    fn held(&self) -> u64 {
        self.models.iter().map(|m| m.held).sum()
    }

    /// The tokenizer of the open model `handle`, if its file has one.
    #[cfg(feature = "gate")]
    pub fn words(&self, handle: u32) -> Option<&agent_tokens::Vocab> {
        self.models.iter().find(|m| m.handle == handle)?.words.as_ref()
    }
}

impl Host for TideHost {
    fn open_model(&mut self, handle: u32, req: &OpenModel) -> Result<(ModelInfo, Engine), i32> {
        let room = self.budget.saturating_sub(self.held());
        let (opened, info, engine) = open::open(handle, req, room, self.class)?;
        self.models.push(opened);
        Ok((info, engine))
    }

    fn close_model(&mut self, handle: u32) {
        self.models.retain(|m| m.handle != handle);
    }

    fn runners(
        &mut self,
        model: u32,
        draft: u32,
    ) -> (Option<&mut dyn Runner>, Option<&mut dyn Runner>) {
        let (mut m, mut d): (Option<&mut dyn Runner>, Option<&mut dyn Runner>) = (None, None);
        for o in self.models.iter_mut() {
            if o.handle == model {
                m = Some(o.runner.as_mut());
            } else if o.handle == draft {
                d = Some(o.runner.as_mut());
            }
        }
        (m, d)
    }

    fn same_vocab(&self, a: u32, b: u32) -> bool {
        let vocab = |h: u32| self.models.iter().find(|m| m.handle == h).map(|m| m.vocab);
        vocab(a).is_some() && vocab(a) == vocab(b)
    }

    fn vault(&mut self) -> &mut dyn Vault {
        &mut self.vault
    }

    /// Milliseconds since boot: the stats need intervals, and the
    /// monotonic clock has them from the first instant, where the wall
    /// clock may not be set yet.
    fn now_ms(&self) -> u64 {
        nonos_libc::mk_uptime_ms().max(0) as u64
    }

    fn describe(&self, handle: u32) -> (&str, u32) {
        self.models.iter().find(|m| m.handle == handle).map_or(("", 0), |m| (m.tier, m.mib))
    }

    fn log(&mut self, kind: u16, source: u16, body: &[u8]) {
        crate::stats::line(kind, source, body);
    }

    fn alive(&self, pid: u32) -> bool {
        nonos_libc::mk_pid_alive(pid)
    }
}
