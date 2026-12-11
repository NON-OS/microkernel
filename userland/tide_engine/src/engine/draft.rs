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
//! Speculative waves: a small model kept in memory proposes each session
//! next tokens, and one wave of the large model checks them all. The draw
//! for a position depends only on the seed and the position, so a proposal
//! is kept exactly when it is the token the large model samples there:
//! speculation changes how many waves a request takes, never its tokens.

use super::runner::Runner;
use super::Engine;
use crate::forward::Row;
use crate::kv::KvCache;
use crate::model::Config;
use crate::sample::sample;
use crate::tide::IoError;
use alloc::vec::Vec;
use tide_abi::errno;

impl Engine {
    /// Pairs the engine with a draft model. Its vocabulary must be the
    /// target, id for id, and it must come before any session opens.
    pub fn attach_draft(
        &mut self,
        cfg: Config,
        sha256: [u8; 32],
        vocab_matches: bool,
    ) -> Result<(), i32> {
        if !self.sessions.is_empty() || !self.kvs.is_empty() {
            return Err(errno::EBUSY);
        }
        if cfg.n_vocab != self.cfg.n_vocab || !vocab_matches {
            return Err(errno::EINVAL);
        }
        self.base.draft_sha256 = sha256;
        self.draft = Some((cfg, Vec::new()));
        Ok(())
    }

    /// How many tokens session `i` may propose: its draft_k, less what its
    /// request and both contexts have room for. The target may yield one
    /// token beyond the proposals.
    fn room(&self, i: usize) -> usize {
        let s = &self.sessions[i];
        let Some((cfg, _)) = &self.draft else { return 0 };
        let Some(remaining) = cfg.n_ctx.checked_sub(s.context.len()) else { return 0 };
        let Some(r) = s.request.as_ref().filter(|r| r.running()) else { return 0 };
        let wanted = (r.max_new as usize).saturating_sub(r.produced.len() + 1);
        let context = self.cfg.n_ctx.saturating_sub(s.context.len() + 1);
        // The last proposal need not be written into the draft cache.
        (s.spec.draft_k as usize).min(wanted).min(context).min(remaining.saturating_add(1))
    }

    /// Propose only for sessions with a row allowance in the target wave.
    pub(super) fn propose(
        &mut self,
        draft: &mut dyn Runner,
        chosen: &[(usize, usize)],
    ) -> Result<(), IoError> {
        if self.draft.is_none() {
            return Ok(());
        }
        let k: Vec<(usize, usize)> = chosen
            .iter()
            .map(|&(i, cap)| (i, self.room(i).min(cap)))
            .filter(|(_, k)| *k > 0)
            .collect();
        let longest = k.iter().map(|(_, k)| *k).max().unwrap_or(0);
        for step in 0..longest {
            let (mut rows, mut tokens, mut last, mut who) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for (i, _) in k.iter().filter(|(_, k)| step < *k) {
                let s = &mut self.sessions[*i];
                if step == 0 {
                    s.draft.proposed.clear();
                    for (j, t) in s.context[s.draft.cached..].iter().enumerate() {
                        rows.push(Row { slot: s.slot, pos: s.draft.cached + j });
                        tokens.push(*t);
                    }
                } else {
                    rows.push(Row { slot: s.slot, pos: s.context.len() + step - 1 });
                    tokens.push(s.draft.proposed[step - 1]);
                }
                last.push(rows.len() - 1);
                who.push(*i);
            }
            let kvs: &mut [KvCache] =
                self.draft.as_mut().map_or(&mut [], |(_, kvs)| kvs.as_mut_slice());
            let logits = draft.run(&rows, &tokens, kvs, &last)?;
            for (l, i) in logits.chunks_exact(self.cfg.n_vocab).zip(who) {
                let s = &mut self.sessions[i];
                s.draft.cached = s.context.len() + step;
                if let Some(r) = s.request.as_ref() {
                    let token = sample(l, &r.sampling, (s.context.len() + step) as u64);
                    s.draft.proposed.push(token);
                }
            }
        }
        Ok(())
    }
}
