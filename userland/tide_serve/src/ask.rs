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
//! One chat request on the engine: the conversation in the model
//! template, its tokens submitted to a session of its own, the waves run
//! until the model ends its turn or runs out, the tokens back to text.

use crate::chat::{split_reasoning, ChatAsk, Reply};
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
}

/// Sampling beyond greedy: llama.cpp server top-k and top-p.
const TOP_K: u32 = 40;
const TOP_P_16: u32 = 62259;

impl Model<'_> {
    pub fn chat(&mut self, ask: &ChatAsk) -> Result<Reply, String> {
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
        let ran = run(e, &mut *self.runner, session, submission);
        let closed = e.close_session(session).map_err(|n| format!("close: errno {n}"));
        let (mut tokens, state) = ran?;
        closed?;
        if state == EndState::Stop {
            tokens.pop();
        }
        let completion_tokens = tokens.len() + (state == EndState::Stop) as usize;
        let mut text = String::from_utf8_lossy(&self.tokenizer.decode(&tokens)).into_owned();
        let cut = ask.stop.iter().filter_map(|s| text.find(s.as_str())).min();
        if let Some(at) = cut {
            text.truncate(at);
        }
        let finish = if state == EndState::Stop || cut.is_some() { "stop" } else { "length" };
        let (text, reasoning) = split_reasoning(&text);
        Ok(Reply { text, reasoning, prompt_tokens: input.len(), completion_tokens, finish })
    }
}

fn run(
    e: &mut Engine,
    runner: &mut dyn Runner,
    session: u64,
    s: Submission,
) -> Result<(Vec<u32>, EndState), String> {
    e.submit(session, s).map_err(|n| format!("submit: errno {n}"))?;
    let mut tokens = Vec::new();
    loop {
        e.step(runner, None, 1).map_err(|err| format!("wave: {err:?}"))?;
        let (got, _, state, _) =
            e.poll(session, usize::MAX).map_err(|n| format!("poll: errno {n}"))?;
        tokens.extend(got);
        if state != EndState::Running {
            return Ok((tokens, state));
        }
    }
}
