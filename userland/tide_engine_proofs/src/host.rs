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

pub use crate::host_state::{Kept, Tiny};
use tide_abi::{errno, ModelInfo, OpenModel};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, Vault};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::pool::Serial;
use tide_engine::service::Host;
use tide_engine::CpuClass;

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

    fn tokenize(&self, _model: u32, text: &str, chat: bool) -> Result<(Vec<u32>, Vec<u32>), i32> {
        if !self.words {
            return Err(errno::ENOSYS);
        }
        let bytes = text.bytes().map(u32::from);
        Ok(match chat {
            true => ([300].into_iter().chain(bytes).chain([301]).collect(), vec![302]),
            false => (bytes.collect(), vec![]),
        })
    }

    fn detokenize(&self, _model: u32, ids: &[u32]) -> Result<Vec<u8>, i32> {
        if !self.words {
            return Err(errno::ENOSYS);
        }
        Ok(ids.iter().filter(|i| **i < 256).map(|i| *i as u8).collect())
    }
}
