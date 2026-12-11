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
//! A Host for the service proofs: the tiny models, named by their files'
//! SHA-256, run resident, with an in-memory vault, a clock that moves 300
//! ms each time it is read, and an event log kept in memory.

use crate::tests::hibernate::Shelf;
use std::cell::Cell;
use tide_abi::{errno, ModelInfo, OpenModel};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, Vault};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::{Config, ModelRefs, Resident as Whole};
use tide_engine::pool::Serial;
use tide_engine::service::Host;
use tide_engine::CpuClass;

/// A model file a test keeps for the host to open.
pub struct Kept<'a> {
    pub store: Whole<'a>,
    pub cfg: Config,
    pub refs: ModelRefs,
    pub sha256: [u8; 32],
}

pub struct Tiny<'a> {
    pub kept: &'a [Kept<'a>],
    pub runners: Vec<(u32, Resident<'a>)>,
    pub shelf: Shelf,
    pub clock: Cell<u64>,
    /// Records logged: kind, source, body.
    pub events: Vec<(u16, u16, Vec<u8>)>,
    /// Processes that have exited.
    pub dead: Vec<u32>,
}

impl<'a> Tiny<'a> {
    pub fn new(kept: &'a [Kept<'a>]) -> Tiny<'a> {
        Tiny {
            kept,
            runners: Vec::new(),
            shelf: Shelf::default(),
            clock: Cell::new(0),
            events: Vec::new(),
            dead: Vec::new(),
        }
    }
}

impl<'a> Host for Tiny<'a> {
    fn open_model(&mut self, handle: u32, req: &OpenModel) -> Result<(ModelInfo, Engine), i32> {
        let k = self.kept.iter().find(|k| k.sha256 == req.model_sha256).ok_or(errno::EACCES)?;
        let c = k.cfg;
        let info = ModelInfo {
            handle,
            n_layers: c.n_layer as u32,
            n_vocab: c.n_vocab as u32,
            n_ctx_max: c.n_ctx as u32,
            n_experts: 0,
            n_experts_used: 0,
            layer_bytes_max: 0,
            resident_bytes: k.store.file.len() as u64,
            streamed: false,
            cpu_class: CpuClass::Scalar,
        };
        let cx =
            Ctx { pool: &Serial, kernels: &SCALAR, store: &k.store, cfg: &k.cfg, refs: &k.refs };
        self.runners.push((handle, Resident::new(cx)));
        Ok((
            info,
            Engine::new(
                c,
                ModelId { sha256: k.sha256, cpu_class: CpuClass::Scalar, engine_version: 1 },
            ),
        ))
    }

    fn close_model(&mut self, handle: u32) {
        self.runners.retain(|(h, _)| *h != handle);
    }

    fn runners(
        &mut self,
        model: u32,
        draft: u32,
    ) -> (Option<&mut dyn Runner>, Option<&mut dyn Runner>) {
        let (mut m, mut d): (Option<&mut dyn Runner>, Option<&mut dyn Runner>) = (None, None);
        for (h, r) in self.runners.iter_mut() {
            if *h == model {
                m = Some(r);
            } else if *h == draft {
                d = Some(r);
            }
        }
        (m, d)
    }

    fn same_vocab(&self, _a: u32, _b: u32) -> bool {
        true
    }

    fn vault(&mut self) -> &mut dyn Vault {
        &mut self.shelf
    }

    fn now_ms(&self) -> u64 {
        self.clock.set(self.clock.get() + 300);
        self.clock.get()
    }

    fn describe(&self, _handle: u32) -> (&str, u32) {
        ("tiny", 1)
    }

    fn log(&mut self, kind: u16, source: u16, body: &[u8]) {
        self.events.push((kind, source, body.to_vec()));
    }

    fn alive(&self, pid: u32) -> bool {
        !self.dead.contains(&pid)
    }
}
