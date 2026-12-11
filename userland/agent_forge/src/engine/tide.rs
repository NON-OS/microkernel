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
//! The engine ABI over Tide, the engine behind `engine.tide` (abi/engine.toml),
//! run in this process on the host: the file of a model loaded whole, each
//! question a session of its own in deterministic mode, its conversation
//! turned into tokens by the vocabulary of the model, the answer generated in
//! waves until a stop token or the token limit, and the request receipt
//! kept by its digest. On NONOS the same calls go to the service by IPC.

use agent_tokens::chat;
use tide_abi::{EndState, KvBits, Mode, Priority};
use tide_bench::{best, Threads};
use tide_engine::engine::{Engine as Core, ModelId, Resident, SessionSpec, Submission};
use tide_engine::forward::Ctx;
use tide_engine::model::Resident as Whole;

use super::abi::{Answer, Ask, Engine, EngineError};
use super::llama::ModelFile;
use super::tide_open::{open, Open};

pub struct Tide {
    pub models: Vec<ModelFile>,
    pool: Threads,
    open: Option<Open>,
}

impl Tide {
    pub fn new(models: Vec<ModelFile>, threads: usize) -> Result<Tide, String> {
        Ok(Tide { models, pool: Threads::new(threads)?, open: None })
    }

    pub fn serves(&self, model: &str) -> bool {
        self.models.iter().any(|m| m.name == model)
    }

    fn load(&mut self, model: &str) -> Result<&Open, EngineError> {
        if self.open.as_ref().is_none_or(|o| o.name != model) {
            self.open = None;
            let file = self
                .models
                .iter()
                .find(|m| m.name == model)
                .ok_or(EngineError::UnknownModel(model.into()))?;
            self.open = Some(open(model, &file.path).map_err(EngineError::Failed)?);
        }
        self.open.as_ref().ok_or(EngineError::UnknownModel(model.into()))
    }
}

impl Engine for Tide {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        self.load(ask.model)?;
        let (pool, Some(o)) = (&self.pool, self.open.as_ref()) else {
            return Err(EngineError::UnknownModel(ask.model.into()));
        };
        let failed = |e: i32| EngineError::Failed(format!("tide answered errno {e}"));
        let turns: Vec<(&str, &str)> =
            ask.messages.iter().map(|m| (m.speaker.word(), m.text.as_str())).collect();
        let (input, stop) = chat(&o.vocab, &turns);
        let store = Whole { file: &o.model.file };
        let kernels = best();
        let mut run = Resident::new(Ctx {
            pool,
            kernels,
            store: &store,
            cfg: &o.model.cfg,
            refs: &o.model.refs,
        });
        let mut core = Core::new(
            o.model.cfg,
            ModelId { sha256: o.sha256, cpu_class: kernels.class, engine_version: 1 },
        );
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: ask.seed,
            kv_bits: KvBits::Q8,
            prefix: [0; 32],
            draft_k: 0,
        };
        let session = core.open_session(spec).map_err(failed)?;
        let temperature_16 = (u64::from(ask.temperature_milli) * 65536 / 1000) as u32;
        let s = Submission {
            input: &input,
            stop: &stop,
            max_new: ask.max_tokens,
            temperature_16,
            top_k: 40,
            top_p_16: 62259,
        };
        let request = core.submit(session, s).map_err(failed)?;
        let mut out = Vec::new();
        loop {
            core.step(&mut run, None, 1)
                .map_err(|e| EngineError::Failed(format!("tide: {e:?}")))?;
            let (tokens, _, state, _) =
                core.poll(session, ask.max_tokens as usize).map_err(failed)?;
            out.extend(tokens);
            if state != EndState::Running {
                break;
            }
        }
        let receipt = core.receipt(request).map_err(failed)?.digest();
        let shown: Vec<u32> = out.iter().copied().filter(|t| !stop.contains(t)).collect();
        let text = String::from_utf8_lossy(&o.vocab.decode(&shown)).into_owned();
        Ok(Answer {
            text,
            tokens_in: input.len() as u64,
            tokens_out: out.len() as u64,
            receipt: Some(receipt),
            // This engine is the forge, made for this one question and
            // gone after it; no engine_agent record ever names its session.
            session: 0,
        })
    }
}
