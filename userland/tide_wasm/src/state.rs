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
//! The one model a page holds, its cache and where the conversation is.
//! A tab runs one thread, so the state lives in a thread-local cell.

use std::cell::RefCell;
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::gguf::Gguf;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, ModelRefs, Resident};
use tide_engine::sample::{sample, Sampling};
use tide_text::{Message, Template, Tokenizer};

pub struct State {
    file: Vec<u8>,
    cfg: Config,
    refs: ModelRefs,
    tok: Tokenizer,
    template: Option<Template>,
    kv: [KvCache; 1],
    /// The position of the next row, the last token sampled, and whether
    /// the end of a turn ends the run (a chat) or not (raw ids).
    pos: usize,
    last: u32,
    turn: bool,
}

thread_local! {
    static HELD: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Holds `s` in place of any model before it.
pub fn set(s: State) {
    HELD.with(|h| *h.borrow_mut() = Some(s));
}

/// `f` on the held model; None when none is loaded.
pub fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    HELD.with(|h| h.borrow_mut().as_mut().map(f))
}

impl State {
    /// The model in `file`, or which step refused it: 1 the GGUF
    /// header, 2 the configuration, 3 the tensors, 4 the tokenizer.
    pub fn load(file: Vec<u8>) -> Result<State, i32> {
        let g = Gguf::parse(&file).map_err(|_| 1)?;
        let cfg = Config::read(&g).map_err(|_| 2)?;
        let refs = ModelRefs::read(&g, &cfg).map_err(|_| 3)?;
        let tok = Tokenizer::read(&g).map_err(|_| 4)?;
        let jinja = g.str(b"tokenizer.chat_template").ok();
        let template = jinja.and_then(|j| Template::detect(&String::from_utf8_lossy(j)).ok());
        let kv = [KvCache::f16(&cfg)];
        drop(g);
        Ok(State { file, cfg, refs, tok, template, kv, pos: 0, last: 0, turn: false })
    }

    /// The user message `text` as the template lays out a turn.
    pub fn chat(&mut self, text: &str) -> Option<u32> {
        let ids = match self.template {
            Some(t) => {
                let (turn, plain) = t.render_marked(&[Message { role: "user", text }], true);
                self.tok.encode_marked(&turn, &plain)
            }
            None => self.tok.encode(text),
        };
        let first = self.start(ids);
        self.turn = true;
        first
    }

    /// A fresh conversation from `ids`: its first token, greedy; None when
    /// it does not fit the context or the heap has no room for its pass.
    pub fn start(&mut self, ids: Vec<u32>) -> Option<u32> {
        if ids.is_empty() || ids.len() >= self.cfg.n_ctx {
            return None;
        }
        self.kv = [KvCache::f16(&self.cfg)];
        self.turn = false;
        let rows: Vec<Row> = (0..ids.len()).map(|pos| Row { slot: 0, pos }).collect();
        self.pos = ids.len();
        self.last = sample(&self.step(&rows, &ids)?, &Sampling::GREEDY, ids.len() as u64);
        Some(self.last)
    }

    /// The token after the last, or None at the end of the context or,
    /// in a chat, of the turn, or when the heap has no room for its pass.
    pub fn next(&mut self) -> Option<u32> {
        if (self.turn && self.tok.ends(self.last)) || self.pos + 1 >= self.cfg.n_ctx {
            return None;
        }
        let pos = self.pos;
        let l = self.step(&[Row { slot: 0, pos }], &[self.last])?;
        self.last = sample(&l, &Sampling::GREEDY, pos as u64 + 1);
        self.pos += 1;
        Some(self.last)
    }

    pub fn piece(&self, token: u32) -> Vec<u8> {
        self.tok.decode(&[token])
    }

    /// The logits after the last of `rows`; None when the heap has no room
    /// for the pass.
    fn step(&mut self, rows: &[Row], ids: &[u32]) -> Option<Vec<f32>> {
        let store = Resident { file: &self.file };
        let kernels = tide_engine::kernels::best();
        let cx =
            Ctx { pool: crate::pool(), kernels, store: &store, cfg: &self.cfg, refs: &self.refs };
        let h = forward(cx, rows, ids, &mut self.kv).ok()?;
        Some(logits(cx, &h[h.len() - self.cfg.n_embd..]))
    }
}
