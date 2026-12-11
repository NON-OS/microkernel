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
//! question a session of its own in deterministic mode on the head it shares
//! with the prompt before (`tide_cache`), its conversation turned into tokens
//! by the vocabulary of the model, the answer generated in waves until a stop
//! token or the token limit, and the request receipt kept by its digest. On
//! NONOS the same calls go to the service by IPC.

use agent_tokens::chat;
use tide_abi::{EndState, Mode, Priority};
use tide_bench::{best, Threads};
use tide_engine::engine::{Engine as Core, Resident, SessionSpec, Submission};
use tide_engine::forward::Ctx;
use tide_engine::model::Resident as Whole;

use super::abi::{Answer, Ask, Engine, EngineError};
use super::llama::ModelFile;
use super::tide_cache::{fresh, keep, on, BITS};
use super::tide_open::{open, Open};

pub struct Tide {
    pub models: Vec<ModelFile>,
    pool: Threads,
    /// The model in memory and the engine that keeps its prompt cache.
    open: Option<(Open, Core)>,
}

impl Tide {
    pub fn new(models: Vec<ModelFile>, threads: usize) -> Result<Tide, String> {
        Ok(Tide { models, pool: Threads::new(threads)?, open: None })
    }

    pub fn serves(&self, model: &str) -> bool {
        self.models.iter().any(|m| m.name == model)
    }

    fn load(&mut self, model: &str) -> Result<(), EngineError> {
        if self.open.as_ref().is_none_or(|(o, _)| o.name != model) {
            self.open = None;
            let file = self.models.iter().find(|m| m.name == model);
            let file = file.ok_or(EngineError::UnknownModel(model.into()))?;
            let o = open(model, &file.path).map_err(EngineError::Failed)?;
            let core = fresh(&o);
            self.open = Some((o, core));
        }
        Ok(())
    }

    fn answer(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        let (pool, Some((o, core))) = (&self.pool, self.open.as_mut()) else {
            return Err(EngineError::UnknownModel(ask.model.into()));
        };
        let failed = |e: i32| EngineError::Failed(format!("tide answered errno {e}"));
        let turns: Vec<(&str, &str)> =
            ask.messages.iter().map(|m| (m.speaker.word(), m.text.as_str())).collect();
        let (input, stop) = chat(&o.vocab, &turns);
        let store = Whole { file: &o.model.file };
        let (kernels, cfg, refs) = (best(), &o.model.cfg, &o.model.refs);
        let mut run = Resident::new(Ctx { pool, kernels, store: &store, cfg, refs });
        let (prefix, held) = on(core, &input).map_err(failed)?;
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: ask.seed,
            kv_bits: BITS,
            prefix,
            draft_k: 0,
        };
        let session = core.open_session(spec).map_err(failed)?;
        let s = Submission {
            input: &input[held..],
            stop: &stop,
            max_new: ask.max_tokens,
            temperature_16: (u64::from(ask.temperature_milli) * 65536 / 1000) as u32,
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
        keep(core, session, input.len()).map_err(failed)?;
        let shown: Vec<u32> = out.iter().copied().filter(|t| !stop.contains(t)).collect();
        let text = String::from_utf8_lossy(&o.vocab.decode(&shown)).into_owned();
        // The engine is the forge, so no engine_agent record names a session.
        let (tokens_in, tokens_out) = (input.len() as u64, out.len() as u64);
        Ok(Answer { text, tokens_in, tokens_out, receipt: Some(receipt), session: 0 })
    }
}

impl Engine for Tide {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        self.load(ask.model)?;
        let answer = self.answer(ask);
        // A request cut short leaves its session open: keep nothing of it.
        if let (Err(_), Some((o, core))) = (&answer, self.open.as_mut()) {
            *core = fresh(o);
        }
        answer
    }
}
