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
//! submit, poll, receipt and status.

use super::dispatch::{done, only, reply};
use super::table::Named;
use super::{Host, Service};
use crate::engine::Submission;
use alloc::vec::Vec;
use tide_abi::{
    errno, Handle, Op, Poll, Reader, Status, Submit, TokensReply, WireError, MAX_FRAME_BYTES,
};

/// The most tokens one poll reply carries: what fits a frame.
const POLL_MAX: usize = (MAX_FRAME_BYTES - 16 - 32) / 4;

/// Each engine numbers its requests from 1; the request of the ABI id is the
/// model handle above the number of the engine, unique across engines.
const LOCAL_BITS: u32 = 40;

fn global(model: u32, local: u64) -> u64 {
    (model as u64) << LOCAL_BITS | local
}

impl Service {
    pub(super) fn submit(
        &mut self,
        caller: u32,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: Submit = only(r)?;
        let input: Vec<u32> = r.tokens(req.n_input).map_err(WireError::errno)?.iter().collect();
        let stop: Vec<u32> = r.tokens(req.n_stop).map_err(WireError::errno)?.iter().collect();
        done(r)?;
        let model = self.named(req.session, caller)?.model;
        let (engine, local) = self.engine_of(req.session, caller)?;
        let ask = Submission {
            input: &input,
            stop: &stop,
            max_new: req.max_new,
            temperature_16: req.temperature_16,
            top_k: req.top_k,
            top_p_16: req.top_p_16,
        };
        let id = global(model, engine.submit(local, ask)?);
        reply(out, Op::Submit, &Handle { id }, &[])
    }

    /// Hands back what the request has made since the last poll. A host
    /// that honours timeout_ms asks `would_wait` first and holds the call
    /// across waves until it would not.
    pub(super) fn poll(
        &mut self,
        caller: u32,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: Poll = only(r)?;
        done(r)?;
        let model = self.named(req.session, caller)?.model;
        let (engine, local) = self.engine_of(req.session, caller)?;
        let (tokens, request, state, position) =
            engine.poll(local, (req.max_tokens as usize).min(POLL_MAX))?;
        let wave = engine.last_wave(local)?;
        let request = global(model, request);
        let body = TokensReply { request, wave, state, n_tokens: tokens.len() as u32, position };
        reply(out, Op::Poll, &body, &[&tokens])
    }

    /// Whether `caller` poll of `session` would find nothing new on a
    /// request that is still running.
    pub fn would_wait(&mut self, caller: u32, session: u64) -> bool {
        self.engine_of(session, caller).is_ok_and(|(e, local)| e.nothing_new(local))
    }

    pub(super) fn receipt(&mut self, r: &mut Reader, out: &mut [u8]) -> Result<usize, i32> {
        let h: Handle = only(r)?;
        done(r)?;
        let (model, local) = ((h.id >> LOCAL_BITS) as u32, h.id & ((1 << LOCAL_BITS) - 1));
        let receipt = self.model(model)?.engine.receipt(local)?;
        reply(out, Op::Receipt, &receipt, &[])
    }

    /// A record carries the request context and output: only the process
    /// whose session holds the request reads it. A receipt names digests
    /// alone and is any to check.
    pub(super) fn record(
        &mut self,
        caller: u32,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let h: Handle = only(r)?;
        done(r)?;
        let (model, local) = ((h.id >> LOCAL_BITS) as u32, h.id & ((1 << LOCAL_BITS) - 1));
        let held = self.model(model)?.engine.session_of(local).ok_or(errno::ENOENT)?;
        let mine = |s: &Named| s.model == model && s.local == held && s.owner == caller;
        if !self.sessions.iter().any(mine) {
            return Err(errno::ENOENT);
        }
        let (head, context, output) = self.model(model)?.engine.record(local)?;
        reply(out, Op::Record, &head, &[&context, &output])
    }

    pub(super) fn status(
        &mut self,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        done(r)?;
        let mut all = Status::default();
        for m in &self.models {
            let (runner, _) = host.runners(m.handle, 0);
            let s = m.engine.status(runner.map_or(0, |r| r.bytes_streamed()));
            all.waves += s.waves;
            all.tokens += s.tokens;
            all.drafted_accepted += s.drafted_accepted;
            all.bytes_streamed += s.bytes_streamed;
            all.sessions_alive += s.sessions_alive;
            all.sessions_active += s.sessions_active;
            all.sessions_asleep += s.sessions_asleep;
            all.kv_bytes += s.kv_bytes;
            all.resident_bytes += s.resident_bytes;
        }
        all.models_open = self.models.len() as u32;
        reply(out, Op::Status, &all, &[])
    }
}
