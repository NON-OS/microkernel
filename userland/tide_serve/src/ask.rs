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
//! One chat request on the engine, in two halves: `start` renders the
//! conversation in the template of the model and submits its tokens to a
//! session of its own; once the waves have run it to its end, `finish`
//! takes its inference record, closes the session and turns the tokens
//! back to text. Between the halves the request rides the waves with any
//! others (`serve`).

use crate::chat::{split_reasoning, ChatAsk, Reply};
use std::path::PathBuf;
use tide_abi::{EndState, KvBits, Mode, Priority};
use tide_engine::engine::{Engine, Runner, SessionSpec, Submission};
use tide_text::{Message, Template, Tokenizer};

pub struct Model<'a> {
    pub engine: Engine,
    pub runner: &'a mut dyn Runner,
    pub tokenizer: Tokenizer,
    pub template: Template,
    /// The most tokens a conversation and its answer may hold.
    pub context: usize,
    /// Where the inference record of each request is written, if anywhere.
    pub records: Option<PathBuf>,
}

/// A request riding the waves.
pub struct Pending {
    pub session: u64,
    pub request: u64,
    pub prompt_tokens: usize,
    pub stop_texts: Vec<String>,
    pub tokens: Vec<u32>,
}

/// Sampling beyond greedy: llama.cpp server top-k and top-p.
const TOP_K: u32 = 40;
const TOP_P_16: u32 = 62259;

impl Model<'_> {
    pub fn start(&mut self, ask: &ChatAsk) -> Result<Pending, String> {
        let messages: Vec<Message> =
            ask.messages.iter().map(|(role, text)| Message { role, text }).collect();
        let input = self.tokenizer.encode(&self.template.render(&messages, true));
        let room = self.context.min(self.engine.cfg.n_ctx).saturating_sub(input.len());
        if room == 0 {
            return Err(format!("the conversation's {} tokens fill the context", input.len()));
        }
        let max_new = ask.max_tokens.map_or(room, |m| (m as usize).min(room)) as u32;
        let mut stop = self.tokenizer.vocab.ends.clone();
        stop.extend(ask.stop.iter().filter_map(|s| self.tokenizer.vocab.ids.get(s.as_str())));
        let greedy = ask.temperature == 0.0;
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: ask.seed,
            kv_bits: KvBits::F16,
            prefix: [0; 32],
            draft_k: 0,
        };
        let e = &mut self.engine;
        let session = e.open_session(spec).map_err(|n| format!("session: errno {n}"))?;
        let submission = Submission {
            input: &input,
            stop: &stop,
            max_new,
            temperature_16: (ask.temperature * 65536.0).round() as u32,
            top_k: if greedy { 0 } else { TOP_K },
            top_p_16: if greedy { 1 << 16 } else { TOP_P_16 },
        };
        match e.submit(session, submission) {
            Ok(request) => Ok(Pending {
                session,
                request,
                prompt_tokens: input.len(),
                stop_texts: ask.stop.clone(),
                tokens: Vec::new(),
            }),
            Err(n) => {
                let closed = e.close_session(session).map_err(|c| format!("close: errno {c}"));
                closed.and(Err(format!("submit: errno {n}")))
            }
        }
    }

    /// The answer of a request the waves have finished in `state`.
    pub fn finish(&mut self, mut p: Pending, state: EndState) -> Result<Reply, String> {
        let record = self.record(&p);
        let closed = self.engine.close_session(p.session).map_err(|n| format!("close: errno {n}"));
        let record = record?;
        closed?;
        if state == EndState::Stop {
            p.tokens.pop();
        }
        let completion_tokens = p.tokens.len() + (state == EndState::Stop) as usize;
        let mut text = String::from_utf8_lossy(&self.tokenizer.decode(&p.tokens)).into_owned();
        let cut = p.stop_texts.iter().filter_map(|s| text.find(s.as_str())).min();
        if let Some(at) = cut {
            text.truncate(at);
        }
        let finish = if state == EndState::Stop || cut.is_some() { "stop" } else { "length" };
        let (text, reasoning) = split_reasoning(&text);
        Ok(Reply {
            text,
            reasoning,
            prompt_tokens: p.prompt_tokens,
            completion_tokens,
            finish,
            record,
        })
    }

    /// The inference record of the request written to the records directory as
    /// `<digest>.bin`; its digest in hex, or None when none is kept.
    fn record(&self, p: &Pending) -> Result<Option<String>, String> {
        let Some(dir) = &self.records else { return Ok(None) };
        let (head, context, output) =
            self.engine.record(p.request).map_err(|n| format!("record: errno {n}"))?;
        let digest: String = head.digest().iter().map(|b| format!("{b:02x}")).collect();
        let bytes = tide_bench::records::encode(&head, &context, &output)?;
        let path = dir.join(format!("{digest}.bin"));
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Some(digest))
    }
}
