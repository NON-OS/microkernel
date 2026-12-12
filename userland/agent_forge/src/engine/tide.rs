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
//! token or the token limit, copying drafts from the question, and the
//! request receipt kept by its digest. On
//! NONOS the same calls go to the service by IPC.

use agent_tokens::chat;
use tide_abi::{EndState, Mode, Priority};
use tide_bench::{best, Threads};
use tide_engine::engine::{Engine as Core, Resident, SessionSpec, Submission};
use tide_engine::forward::Ctx;
use tide_engine::model::Resident as Whole;

use super::abi::{Answer, Ask, EngineError};
use super::llama::ModelFile;
use super::tide_cache::{fresh, keep, on, BITS};
use super::tide_open::{open, Open};
use super::tide_spent::Spent;

pub struct Tide {
    pub models: Vec<ModelFile>,
    pool: Threads,
    /// The model in memory and the engine that keeps its prompt cache.
    pub(super) open: Option<(Open, Core)>,
    /// What the engines closed so far spent, and the tokens of every question.
    pub(super) spent: Spent,
}

impl Tide {
    pub fn new(models: Vec<ModelFile>, threads: usize) -> Result<Tide, String> {
        Ok(Tide { models, pool: Threads::new(threads)?, open: None, spent: Spent::default() })
    }

    pub fn serves(&self, model: &str) -> bool {
        self.models.iter().any(|m| m.name == model)
    }

    pub(super) fn load(&mut self, model: &str) -> Result<(), EngineError> {
        if self.open.as_ref().is_none_or(|(o, _)| o.name != model) {
            self.retire();
            let file = self.models.iter().find(|m| m.name == model);
            let file = file.ok_or(EngineError::UnknownModel(model.into()))?;
            let o = open(model, &file.path).map_err(EngineError::Failed)?;
            let core = fresh(&o);
            self.open = Some((o, core));
        }
        Ok(())
    }

    pub(super) fn answer(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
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
        (self.spent.input, self.spent.held) =
            (self.spent.input + input.len() as u64, self.spent.held + held as u64);
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: ask.seed,
            kv_bits: BITS,
            prefix,
            draft_k: 0,
        };
        let session = core.open_session(spec).map_err(failed)?;
        // The answer of a coder is mostly code the question shows it, so the
        // question is the source of copy drafts: runs of it are proposed
        // and each wave keeps those it makes itself (`engine/copy.rs`).
        core.put_source(session, &input).map_err(failed)?;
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
