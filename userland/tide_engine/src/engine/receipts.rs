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
//! Receipts kept for finished requests, and the counters status reports.

use super::{Engine, SessionSpec};
use tide_abi::{errno, Receipt, Status};

/// The receipts kept for `receipt` to find; older ones fall away.
const RECEIPTS_KEPT: usize = 4096;

impl Engine {
    /// The receipt fields the every request shares of a session.
    pub(super) fn base_for(&self, spec: &SessionSpec) -> Receipt {
        let drafted = spec.draft_k != 0 && self.draft.is_some();
        Receipt {
            mode: spec.mode,
            kv_bits: spec.kv_bits,
            prefix: spec.prefix,
            draft_k: if drafted { spec.draft_k } else { 0 },
            draft_sha256: if drafted { self.base.draft_sha256 } else { [0; 32] },
            ..self.base
        }
    }

    pub(super) fn keep_receipt(&mut self, request: u64, r: Receipt) {
        if self.receipts.len() == RECEIPTS_KEPT {
            self.receipts.pop_front();
        }
        self.receipts.push_back((request, r));
    }

    /// Names the fitted model the runner of the engine serves the model with in
    /// every receipt from now on; all zero names none.
    pub fn set_fitted(&mut self, fitted_sha256: [u8; 32]) {
        self.base.fitted_sha256 = fitted_sha256;
    }

    /// The digest every receipt names the model of this engine by.
    pub fn model_sha256(&self) -> [u8; 32] {
        self.base.model_sha256
    }

    /// The CPU class the kernels of this engine run, as its receipts name it.
    pub fn cpu_class(&self) -> tide_abi::CpuClass {
        self.base.cpu_class
    }

    /// The answers kept for the drafter to learn from, and none left.
    pub fn take_lessons(&mut self) -> alloc::vec::Vec<crate::adapt::Lesson> {
        self.lessons.take()
    }

    /// Deterministic requests asked of the memo, and those it answered.
    pub fn memo_counts(&self) -> (u64, u64) {
        (self.memo.asked, self.memo.answered)
    }

    pub fn receipt(&self, request: u64) -> Result<Receipt, i32> {
        self.receipts
            .iter()
            .rev()
            .find(|(id, _)| *id == request)
            .map(|(_, r)| *r)
            .ok_or(errno::ENOENT)
    }

    /// The wave that made the latest token for this session.
    pub fn last_wave(&mut self, session: u64) -> Result<u64, i32> {
        Ok(self.session_mut(session)?.request.as_ref().map_or(0, |r| r.last_wave))
    }

    pub fn status(&self, bytes_streamed: u64) -> Status {
        Status {
            waves: self.waves,
            tokens: self.tokens,
            bytes_streamed,
            sessions_alive: self.sessions.len() as u32,
            sessions_active: self.sessions.iter().filter(|s| s.busy()).count() as u32,
            sessions_asleep: self.sessions.iter().filter(|s| s.asleep).count() as u32,
            drafted_accepted: self.accepted,
            models_open: 1 + self.draft.is_some() as u32,
            kv_bytes: self
                .kvs
                .iter()
                .chain(self.prefixes.iter().map(|p| &*p.cache))
                .map(|k| k.bytes() as u64)
                .sum(),
            ..Status::default()
        }
    }
}
