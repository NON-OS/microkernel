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
    OpenModel, OpenSession, Poll, Priority, Status, Submit, Text, TextTokens, TokensReply,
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
/// How long the open of a model may take: engine.tide reads every byte of
/// its file and checks it, and a file of gigabytes on a slow stick is
/// minutes of reading.
const OPEN_MS: u32 = 10 * 60 * 1000;
const POLL_MS: u32 = 1_000;
const POLL_TOKENS: u32 = 256;

/// An answer read whole: its tokens and their text.
type Answered = (Vec<u32>, Vec<u8>);

/// An ask submitted and not yet answered.
struct Pending {
    session: u64,
    max_new: u32,
    start: u64,
    ids: Vec<u32>,
    /// The bytes of the answer already handed on.
    shown: usize,
}

/// The answers of `ask_together`, in the order asked, how many sessions
/// were open together at most, and the refusal that held the rest back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Together {
    pub answers: Vec<Answer>,
    pub held: usize,
    pub refused: Option<&'static str>,
}

/// Whether a refused session is one to wait for: engine.tide is busy or
/// has no room for another session now.
fn waits(why: &str) -> bool {
    why == crate::tide_wire::errno_line(Op::OpenSession, tide_abi::errno::EBUSY)
        || why == crate::tide_wire::errno_line(Op::OpenSession, tide_abi::errno::ENOMEM)
}

pub struct Tide<W, T, C> {
    pub wire: W,
    pub tokens: T,
    pub clock: C,
    /// The sha256 of the coder model in the signed catalogue.
    pub model: [u8; 32],
    /// The most one ask may take, from submit to its last token.
    pub budget_ms: u64,
    handle: Option<u32>,
    info: Option<ModelInfo>,
}

impl<W: Wire, T: Tokenizer, C: Clock> Tide<W, T, C> {
    pub fn new(wire: W, tokens: T, clock: C, model: [u8; 32], budget_ms: u64) -> Self {
        Tide { wire, tokens, clock, model, budget_ms, handle: None, info: None }
    }

    /// Opens the coder model, if it is not open yet: what engine.tide says of
    /// it (its handle, and whether it is streamed from the drive), or why it
    /// did not open it.
    pub fn open(&mut self) -> Result<ModelInfo, &'static str> {
        let mut buf = alloc::vec![0u8; REPLY_BYTES];
        self.model(&mut buf)?;
        self.info.ok_or("engine.tide sent a reply this agent cannot read")
    }

    /// Closes the coder model this client opened; the next ask opens it
    /// again. A failure changes nothing here: engine.tide closes the models
    /// of a client that has exited.
    pub fn close_model(&mut self) {
        let Some(h) = self.handle.take() else { return };
        self.info = None;
        let mut buf = alloc::vec![0u8; REPLY_BYTES];
        let _ = call(
            &mut self.wire,
            Op::CloseModel,
            &Handle { id: u64::from(h) },
            &[],
            CALL_MS,
            &mut buf,
            |_: crate::tide_wire::Nothing, _| Ok(()),
        );
    }

    /// What engine.tide holds now: its sessions, and the bytes of its
    /// models and caches.
    pub fn status(&mut self) -> Result<Status, &'static str> {
        let mut buf = alloc::vec![0u8; REPLY_BYTES];
        let mut got = None;
        call(
            &mut self.wire,
            Op::Status,
            &crate::tide_wire::Nothing,
            &[],
            CALL_MS,
            &mut buf,
            |s: Status, _| {
                got = Some(s);
                Ok(())
            },
        )?;
        got.ok_or("engine.tide sent a reply this agent cannot read")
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
        let mut info = None;
        call(&mut self.wire, Op::OpenModel, &open, &[], OPEN_MS, buf, |m: ModelInfo, _| {
            info = Some(m);
            Ok(())
        })?;
        let info = info.ok_or("engine.tide sent a reply this agent cannot read")?;
        self.handle = Some(info.handle);
        self.info = Some(info);
        Ok(info.handle)
    }

    fn session(&mut self, model: u32, buf: &mut [u8]) -> Result<u64, &'static str> {
        self.session_at(model, Priority::Interactive, buf)
    }

    fn session_at(
        &mut self,
        model: u32,
        priority: Priority,
        buf: &mut [u8],
    ) -> Result<u64, &'static str> {
        let open = OpenSession {
            model,
            draft: 0,
            priority,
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

    /// The prompt as one user turn of the chat of the model, and the tokens
    /// that end its turn.
    fn prompt(
        &mut self,
        model: u32,
        text: &str,
        buf: &mut [u8],
    ) -> Result<(Vec<u32>, Vec<u32>), &'static str> {
        if !self.tokens.on_engine() {
            return Ok(self.tokens.prompt(text));
        }
        let n =
            u32::try_from(text.len()).map_err(|_| "the ask is larger than engine.tide takes")?;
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

    /// Submits `prompt` on `session`; the answer is read with `poll_once`.
    fn submit(
        &mut self,
        model: u32,
        session: u64,
        prompt: &str,
        max_new: u32,
        buf: &mut [u8],
    ) -> Result<Pending, &'static str> {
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
        Ok(Pending { session, max_new, start, ids: Vec::new(), shown: 0 })
    }

    /// One poll of `p`: the answer once the model stopped, None while it
    /// runs. Each whole character new since the last poll goes to `piece`;
    /// a character split between polls waits for the next.
    fn poll_once(
        &mut self,
        model: u32,
        p: &mut Pending,
        wait_ms: u32,
        buf: &mut [u8],
        piece: &mut dyn FnMut(&str),
    ) -> Result<Option<Answered>, &'static str> {
        if self.clock.now_ms().saturating_sub(p.start) > self.budget_ms {
            return Err("engine.tide did not finish the answer in the time given");
        }
        let poll = Poll { session: p.session, max_tokens: POLL_TOKENS, timeout_ms: wait_ms };
        let mut state = EndState::Running;
        let before = p.ids.len();
        let out = &mut p.ids;
        call(&mut self.wire, Op::Poll, &poll, &[], wait_ms + CALL_MS, buf, |t: TokensReply, r| {
            state = t.state;
            out.extend(
                r.tokens(t.n_tokens)
                    .map_err(|_| "engine.tide sent a reply this agent cannot read")?
                    .iter(),
            );
            Ok(())
        })?;
        if p.ids.len() > p.max_new as usize + POLL_TOKENS as usize {
            return Err("engine.tide sent more tokens than were asked for");
        }
        if state == EndState::Running && p.ids.len() == before {
            return Ok(None);
        }
        let bytes = self.text(model, &p.ids, buf)?;
        let whole = match core::str::from_utf8(&bytes) {
            Ok(_) => bytes.len(),
            Err(e) => e.valid_up_to(),
        };
        if whole > p.shown {
            if let Ok(text) = core::str::from_utf8(&bytes[p.shown..whole]) {
                piece(text);
            }
            p.shown = whole;
        }
        match state {
            EndState::Running => Ok(None),
            EndState::Stop => Ok(Some((core::mem::take(&mut p.ids), bytes))),
            EndState::Length => Err("the answer ran past the length allowed"),
            EndState::Cancelled => Err("engine.tide stopped the answer half way"),
            EndState::Context => Err("the ask did not fit the context of the coder model"),
            EndState::Memory => Err("engine.tide had no room in memory for the answer"),
        }
    }

    /// Tokens until the model stops, the answer runs out of room, or the
    /// budget is spent.
    fn answer(
        &mut self,
        model: u32,
        session: u64,
        prompt: &str,
        max_new: u32,
        buf: &mut [u8],
        piece: &mut dyn FnMut(&str),
    ) -> Result<Answered, &'static str> {
        let mut p = self.submit(model, session, prompt, max_new, buf)?;
        loop {
            if let Some(done) = self.poll_once(model, &mut p, POLL_MS, buf, piece)? {
                return Ok(done);
            }
        }
    }

    /// The answers to `asks`, each a prompt and its most new tokens, from
    /// sessions open at the same time so the model writes them in the same
    /// waves. Each piece goes to `piece` with the place of its ask. When
    /// engine.tide refuses a session for room or work, the asks left wait
    /// for a place and are answered as those open finish: `held` says how
    /// many were open together at most.
    pub fn ask_together(
        &mut self,
        asks: &[(&str, u32)],
        piece: &mut dyn FnMut(usize, &str),
    ) -> Together {
        let mut answers: Vec<Option<Answer>> = asks.iter().map(|_| None).collect();
        let mut buf = alloc::vec![0u8; REPLY_BYTES];
        let model = match self.model(&mut buf) {
            Ok(m) => m,
            Err(why) => {
                let answers = asks.iter().map(|_| Err(why)).collect();
                return Together { answers, held: 0, refused: None };
            }
        };
        let mut open: Vec<(usize, Pending)> = Vec::new();
        let (mut next, mut held, mut refused) = (0usize, 0usize, None);
        loop {
            // Open as many as engine.tide takes; a refusal for room or work
            // waits for an open one to finish, any other ends that ask.
            while next < asks.len() && (refused.is_none() || open.is_empty()) {
                let priority = if asks.len() > 1 { Priority::Wave } else { Priority::Interactive };
                let started = self.session_at(model, priority, &mut buf).and_then(|s| {
                    let (prompt, max_new) = asks[next];
                    self.submit(model, s, prompt, max_new, &mut buf)
                        .inspect_err(|_| self.close(s, &mut buf))
                });
                match started {
                    Ok(p) => {
                        open.push((next, p));
                        held = held.max(open.len());
                        next += 1;
                    }
                    Err(why) if waits(why) && !open.is_empty() => {
                        refused = Some(why);
                        break;
                    }
                    Err(why) => {
                        answers[next] = Some(Err(why));
                        next += 1;
                    }
                }
            }
            if open.is_empty() {
                break;
            }
            let wait = if open.len() > 1 { 0 } else { POLL_MS };
            let mut i = 0;
            while i < open.len() {
                let at = open[i].0;
                let got =
                    self.poll_once(model, &mut open[i].1, wait, &mut buf, &mut |t| piece(at, t));
                match got {
                    Ok(None) => i += 1,
                    done => {
                        let (_, p) = open.remove(i);
                        self.close(p.session, &mut buf);
                        answers[at] = Some(done.and_then(|d| {
                            let d = d.ok_or("engine.tide stopped the answer half way")?;
                            String::from_utf8(d.1)
                                .map_err(|_| "the answer of the coder model was not text")
                        }));
                    }
                }
            }
        }
        let answers =
            answers.into_iter().map(|a| a.unwrap_or(Err("the ask was never sent"))).collect();
        Together { answers, held, refused }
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
