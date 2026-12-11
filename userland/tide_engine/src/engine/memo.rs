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
//! Exact memoisation: a deterministic request whose receipt inputs equal a
//! finished its is answered from the tokens of that request, no wave run.
//! Deterministic mode makes the tokens a function of exactly those inputs
//! (the model, its fitted model, adapter and draft, the session cache
//! precision and prefix, the whole context, the sampling and its seed),
//! so the answer is the one a run would give and its receipt the same,
//! byte for byte; a replay of its record re-runs and matches. The key is
//! the receipt the request would get, its output left out, with the two
//! inputs a receipt does not carry: the token budget and the stop tokens.
//! The tokens join the context of the session uncached, so its next request
//! writes them into the cache as it writes its own input.

use super::request::Request;
use super::Engine;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use nonos_hash::sha256;
use tide_abi::{errno, EndState, Receipt};

/// Answers kept, and the tokens they may hold together; the oldest go first.
const KEPT: usize = 1024;
const TOKENS: usize = 1 << 20;

#[derive(Default)]
pub struct Memo {
    kept: VecDeque<([u8; 32], Vec<u32>, EndState)>,
    tokens: usize,
    /// Deterministic requests asked of the memo, and those it answered.
    pub asked: u64,
    pub answered: u64,
}

impl Memo {
    /// The tokens and end of the finished request whose key is `key`.
    pub fn find(&mut self, key: &[u8; 32]) -> Option<(Vec<u32>, EndState)> {
        self.asked += 1;
        let (_, tokens, end) = self.kept.iter().find(|(k, _, _)| k == key)?;
        self.answered += 1;
        Some((tokens.clone(), *end))
    }

    /// Keeps the answer of a finished request under `key`. A request that was
    /// cancelled is not an answer to its inputs and is not kept.
    pub fn keep(&mut self, key: [u8; 32], tokens: &[u32], end: EndState) {
        if matches!(end, EndState::Running | EndState::Cancelled) || tokens.len() > TOKENS {
            return;
        }
        if self.kept.iter().any(|(k, _, _)| *k == key) {
            return;
        }
        while self.kept.len() == KEPT || self.tokens + tokens.len() > TOKENS {
            let Some((_, gone, _)) = self.kept.pop_front() else { break };
            self.tokens -= gone.len();
        }
        self.tokens += tokens.len();
        self.kept.push_back((key, tokens.to_vec(), end));
    }
}

/// The memo key of `r` on a session whose receipts share `base`.
pub fn key(base: &Receipt, r: &Request) -> [u8; 32] {
    let unanswered = Receipt {
        output_sha256: [0; 32],
        n_output: 0,
        end_state: EndState::Running,
        ..r.receipt(base)
    };
    let mut bytes = b"tide.memo.v1".to_vec();
    bytes.extend_from_slice(&unanswered.sealed());
    bytes.extend_from_slice(&r.max_new.to_le_bytes());
    bytes.extend_from_slice(&(r.stop.len() as u32).to_le_bytes());
    r.stop.iter().for_each(|t| bytes.extend_from_slice(&t.to_le_bytes()));
    sha256(&bytes)
}

impl Engine {
    /// Gives the new request of the session its key and, if the memo holds an
    /// answer for it, that answer: its tokens, its end, its receipt.
    pub(super) fn answer_from_memo(&mut self, session: u64, base: &Receipt) -> Result<(), i32> {
        let r = self.session_mut(session)?.request.as_mut().ok_or(errno::ENOENT)?;
        let k = key(base, r);
        r.memo = Some(k);
        let Some((tokens, end)) = self.memo.find(&k) else { return Ok(()) };
        let s = self.session_mut(session)?;
        s.context.extend_from_slice(&tokens);
        let r = s.request.as_mut().ok_or(errno::ENOENT)?;
        r.produced = tokens;
        r.state = end;
        let (id, receipt) = (r.id, r.receipt(base));
        self.keep_receipt(id, receipt);
        Ok(())
    }
}
