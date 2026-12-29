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

//! The model port on NONOS: engine.tide over IPC (abi/engine.toml).
//!
//! One ask opens a session on the coder model, submits the prompt as
//! tokens, polls until the model stops, and closes the session. Every way
//! it can go wrong ends the ask with one line the run keeps: the model is
//! missing, the engine is busy or out of memory, it stopped half way, the
//! answer ran past its length, the reply cannot be read, or the answer is
//! not text. A deadline bounds the whole ask, so it never hangs.

use alloc::string::String;
use alloc::vec::Vec;

use tide_abi::{
    pack_text, text_words, unpack_text, EndState, Handle, Ids, KvBits, Mode, ModelInfo, Op,
    OpenModel, OpenSession, Poll, Priority, Submit, Text, TextTokens, TokensReply,
};

use crate::ports::{Answer, Engine};
pub use crate::tide_wire::Wire;
use crate::tide_wire::{call, REPLY_BYTES};

/// The tokens of the model, from its own vocabulary.
pub trait Tokenizer {
    /// The prompt as the model's chat turns, and the tokens that end a turn.
    fn prompt(&self, text: &str) -> (Vec<u32>, Vec<u32>);
    /// The bytes of `ids`, special tokens left out.
    fn text(&self, ids: &[u32]) -> Vec<u8>;
    /// Whether engine.tide does the tokenizing (`OnEngine`) and these two
    /// are never asked.
    fn on_engine(&self) -> bool {
        false
    }
}

/// The tokens as engine.tide reads them with the vocabulary of the model
/// (abi/engine.toml tokenize, detokenize), for an agent that holds none of
/// the files of the model: the case on NONOS.
pub struct OnEngine;

impl Tokenizer for OnEngine {
    fn prompt(&self, _text: &str) -> (Vec<u32>, Vec<u32>) {
        (Vec::new(), Vec::new())
    }
    fn text(&self, _ids: &[u32]) -> Vec<u8> {
        Vec::new()
    }
    fn on_engine(&self) -> bool {
        true
    }
}

/// Milliseconds from any fixed start.
pub trait Clock {
    fn now_ms(&mut self) -> u64;
}

/// How long one call to engine.tide may take, and one poll at most.
const CALL_MS: u32 = 10_000;
const POLL_MS: u32 = 1_000;
const POLL_TOKENS: u32 = 256;

pub struct Tide<W, T, C> {
    pub wire: W,
    pub tokens: T,
    pub clock: C,
    /// The sha256 of the coder model in the signed catalogue.
    pub model: [u8; 32],
    /// The most one ask may take, from submit to its last token.
    pub budget_ms: u64,
    handle: Option<u32>,
}

impl<W: Wire, T: Tokenizer, C: Clock> Tide<W, T, C> {
    pub fn new(wire: W, tokens: T, clock: C, model: [u8; 32], budget_ms: u64) -> Self {
        Tide { wire, tokens, clock, model, budget_ms, handle: None }
    }

    fn model(&mut self, buf: &mut [u8]) -> Result<u32, &'static str> {
        if let Some(h) = self.handle {
            return Ok(h);
        }
        let open = OpenModel {
            model_sha256: self.model,
            fitted_sha256: [0; 32],
            adapter_sha256: [0; 32],
            flags: 0,
        };
        let mut handle = 0;
        call(&mut self.wire, Op::OpenModel, &open, &[], CALL_MS, buf, |m: ModelInfo, _| {
            handle = m.handle;
            Ok(())
        })?;
        self.handle = Some(handle);
        Ok(handle)
    }

    fn session(&mut self, model: u32, buf: &mut [u8]) -> Result<u64, &'static str> {
        let open = OpenSession {
            model,
            draft: 0,
            priority: Priority::Interactive,
            mode: Mode::Deterministic,
            seed: 1,
            kv_bits: KvBits::Q8,
            draft_k: 0,
            prefix: [0; 32],
        };
        let mut id = 0;
        call(&mut self.wire, Op::OpenSession, &open, &[], CALL_MS, buf, |h: Handle, _| {
            id = h.id;
            Ok(())
        })?;
        Ok(id)
    }

    /// Tokens until the model stops, the answer runs out of room, or the
    /// budget is spent.
    /// The prompt as one user turn of the chat of the model, and the tokens
    /// that end its turn.
    fn prompt(&mut self, model: u32, text: &str, buf: &mut [u8]) -> Result<(Vec<u32>, Vec<u32>), &'static str> {
        if !self.tokens.on_engine() {
            return Ok(self.tokens.prompt(text));
        }
        let n = u32::try_from(text.len()).map_err(|_| "the ask is larger than engine.tide takes")?;
        let mut words = alloc::vec![0u32; text_words(n) as usize];
        pack_text(text.as_bytes(), &mut words).map_err(|_| "the ask could not be packed")?;
        let body = Text { model, chat: 1, n_bytes: n };
        let mut out = (Vec::new(), Vec::new());
        call(&mut self.wire, Op::Tokenize, &body, &[&words], CALL_MS, buf, |t: TextTokens, r| {
            let bad = |_| "engine.tide sent a reply this agent cannot read";
            out.0 = r.tokens(t.n_tokens).map_err(bad)?.iter().collect();
            out.1 = r.tokens(t.n_stop).map_err(bad)?.iter().collect();
            Ok(())
        })?;
        Ok(out)
    }

    /// The bytes of `ids`, special tokens left out.
    fn text(&mut self, model: u32, ids: &[u32], buf: &mut [u8]) -> Result<Vec<u8>, &'static str> {
        if !self.tokens.on_engine() {
            return Ok(self.tokens.text(ids));
        }
        let mut bytes = Vec::new();
        let body = Ids { model, n_tokens: ids.len() as u32 };
        call(&mut self.wire, Op::Detokenize, &body, &[ids], CALL_MS, buf, |t: Text, r| {
            let bad = |_| "engine.tide sent a reply this agent cannot read";
            let words: Vec<u32> = r.tokens(text_words(t.n_bytes)).map_err(bad)?.iter().collect();
            bytes = alloc::vec![0u8; t.n_bytes as usize];
            unpack_text(&words, t.n_bytes, &mut bytes).map_err(bad)
        })?;
        Ok(bytes)
    }

    #[allow(clippy::too_many_arguments)]
    fn answer(
        &mut self,
        model: u32,
        session: u64,
        prompt: &str,
        max_new: u32,
        buf: &mut [u8],
        piece: &mut dyn FnMut(&str),
    ) -> Result<(Vec<u32>, Vec<u8>), &'static str> {
        let (input, stop) = self.prompt(model, prompt, buf)?;
        let submit = Submit {
            session,
            max_new,
            n_input: input.len() as u32,
            n_stop: stop.len() as u32,
            temperature_16: 0,
            top_k: 1,
            top_p_16: 1 << 16,
        };
        call(
            &mut self.wire,
            Op::Submit,
            &submit,
            &[&input, &stop],
            CALL_MS,
            buf,
            |_: Handle, _| Ok(()),
        )?;
        let start = self.clock.now_ms();
        let mut out = Vec::new();
        // The bytes of the answer already handed to `piece`: only whole
        // characters go, so a character split between polls waits.
        let mut shown = 0;
        loop {
            if self.clock.now_ms().saturating_sub(start) > self.budget_ms {
                return Err("engine.tide did not finish the answer in the time given");
            }
            let poll = Poll { session, max_tokens: POLL_TOKENS, timeout_ms: POLL_MS };
            let mut state = EndState::Running;
            call(
                &mut self.wire,
                Op::Poll,
                &poll,
                &[],
                POLL_MS + CALL_MS,
                buf,
                |t: TokensReply, r| {
                    state = t.state;
                    out.extend(
                        r.tokens(t.n_tokens)
                            .map_err(|_| "engine.tide sent a reply this agent cannot read")?
                            .iter(),
                    );
                    Ok(())
                },
            )?;
            if out.len() > max_new as usize + POLL_TOKENS as usize {
                return Err("engine.tide sent more tokens than were asked for");
            }
            let bytes = self.text(model, &out, buf)?;
            let whole = match core::str::from_utf8(&bytes) {
                Ok(_) => bytes.len(),
                Err(e) => e.valid_up_to(),
            };
            if whole > shown {
                if let Ok(text) = core::str::from_utf8(&bytes[shown..whole]) {
                    piece(text);
                }
                shown = whole;
            }
            match state {
                EndState::Running => continue,
                EndState::Stop => {
                    let bytes = self.text(model, &out, buf)?;
                    return Ok((out, bytes));
                }
                EndState::Length => return Err("the answer ran past the length allowed"),
                EndState::Cancelled => return Err("engine.tide stopped the answer half way"),
                EndState::Context => return Err("the ask did not fit the coder model's context"),
            }
        }
    }

    /// Ends a session, whatever its state; a failure here changes nothing.
    fn close(&mut self, session: u64, buf: &mut [u8]) {
        let h = Handle { id: session };
        let _ = call(
            &mut self.wire,
            Op::Cancel,
            &h,
            &[],
            CALL_MS,
            buf,
            |_: crate::tide_wire::Nothing, _| Ok(()),
        );
        let _ = call(
            &mut self.wire,
            Op::CloseSession,
            &h,
            &[],
            CALL_MS,
            buf,
            |_: crate::tide_wire::Nothing, _| Ok(()),
        );
    }
}

impl<W: Wire, T: Tokenizer, C: Clock> Engine for Tide<W, T, C> {
    fn ask(&mut self, prompt: &str, max_new: u32) -> Answer {
        self.ask_shown(prompt, max_new, &mut |_| {})
    }

    /// The answer, each whole piece handed to `piece` as its tokens come.
    fn ask_shown(&mut self, prompt: &str, max_new: u32, piece: &mut dyn FnMut(&str)) -> Answer {
        let mut buf = alloc::vec![0u8; REPLY_BYTES];
        let model = self.model(&mut buf)?;
        let session = self.session(model, &mut buf)?;
        let got = self.answer(model, session, prompt, max_new, &mut buf, piece);
        self.close(session, &mut buf);
        let (_, bytes) = got?;
        String::from_utf8(bytes).map_err(|_| "the answer of the coder model was not text")
    }
}
