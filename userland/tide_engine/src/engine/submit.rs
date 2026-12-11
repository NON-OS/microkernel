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
//! submit, poll and cancel, with the refusals docs/abi/engine.md names.

use super::{Engine, Request};
use crate::sample::Sampling;
use alloc::vec::Vec;
use tide_abi::{errno, token_digest, EndState, Mode};

/// What submit carries besides the session.
pub struct Submission<'a> {
    pub input: &'a [u32],
    pub stop: &'a [u32],
    pub max_new: u32,
    /// The seed is that of the session; the rest is that of the request.
    pub temperature_16: u32,
    pub top_k: u32,
    pub top_p_16: u32,
}

impl Engine {
    pub fn submit(&mut self, session: u64, s: Submission) -> Result<u64, i32> {
        let (n_vocab, wave) = (self.cfg.n_vocab as u32, self.waves);
        let id = self.next_request;
        let spec = self.session_mut(session)?.spec;
        let base = self.base_for(&spec);
        let sess = self.session_mut(session)?;
        if sess.busy() {
            return Err(errno::EBUSY);
        }
        // A token is sampled from the logits of a token run: one must be.
        let idle = s.max_new > 0 && s.input.is_empty() && sess.cached == sess.context.len();
        if idle || s.input.iter().chain(s.stop).any(|t| *t >= n_vocab) {
            return Err(errno::EINVAL);
        }
        let (total, slot) = (sess.context.len() + s.input.len() + s.max_new as usize, sess.slot);
        self.admit_cache(slot, total)?;
        let sess = self.session_mut(session)?;
        let start_position = sess.context.len() as u64;
        sess.context.extend_from_slice(s.input);
        let sampling = Sampling {
            seed: sess.spec.seed,
            temperature_16: s.temperature_16,
            top_k: s.top_k,
            top_p_16: s.top_p_16,
        };
        let request = Request {
            id,
            max_new: s.max_new,
            stop: s.stop.to_vec(),
            sampling,
            produced: Vec::new(),
            delivered: 0,
            state: if s.max_new == 0 && sess.cached == sess.context.len() {
                EndState::Length
            } else {
                EndState::Running
            },
            start_position,
            n_input: s.input.len() as u32,
            input_sha256: token_digest(sess.context.iter().copied()),
            last_wave: wave,
            memo: None,
        };
        let receipt = (!request.running()).then(|| request.receipt(&base));
        sess.request = Some(request);
        self.next_request += 1;
        if let Some(receipt) = receipt {
            self.keep_receipt(id, receipt);
        } else if base.mode == Mode::Deterministic {
            self.answer_from_memo(session, &base)?;
        }
        Ok(id)
    }

    /// Tokens produced since the last poll, at most `max`, and where the
    /// request stands. The tokens of a finished request stay readable until the
    /// next submit.
    pub fn poll(
        &mut self,
        session: u64,
        max: usize,
    ) -> Result<(Vec<u32>, u64, EndState, u64), i32> {
        let r = self.session_mut(session)?.request.as_mut().ok_or(errno::ENOENT)?;
        let end = r.produced.len().min(r.delivered.saturating_add(max));
        let tokens = r.produced[r.delivered..end].to_vec();
        let position = r.start_position + r.n_input as u64 + r.delivered as u64;
        r.delivered = end;
        Ok((tokens, r.id, r.state, position))
    }

    /// Whether the request of the session is running with nothing to hand out.
    pub fn nothing_new(&mut self, session: u64) -> bool {
        self.session_mut(session).is_ok_and(|s| {
            s.request.as_ref().is_some_and(|r| r.running() && r.delivered == r.produced.len())
        })
    }

    /// Stops the running request of the session; its receipt says so.
    pub fn cancel(&mut self, session: u64) -> Result<(), i32> {
        let spec = self.session_mut(session)?.spec;
        let base = self.base_for(&spec);
        let r = self.session_mut(session)?.request.as_mut().ok_or(errno::ENOENT)?;
        if !r.running() {
            return Ok(());
        }
        r.state = EndState::Cancelled;
        let (id, receipt) = (r.id, r.receipt(&base));
        self.keep_receipt(id, receipt);
        Ok(())
    }
}
