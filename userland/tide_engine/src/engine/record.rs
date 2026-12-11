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
//! Inference records, and their check by re-execution. A record is a
//! the receipt of finished request with the context of the session before its output
//! and the output itself. Re-running the context as one request of a fresh
//! session, with the sampling of the receipt, gives the same output: every row
//! result is the same alone or in a batch, and the draw of the sampler depends
//! only on the seed and the position.

use super::runner::Runner;
use super::verdict::{first_divergence, Verdict};
use super::{Engine, ModelId, SessionSpec, Submission};
use crate::kernels::KERNEL_SET;
use crate::model::Config;
use crate::tide::IoError;
use alloc::vec::Vec;
use tide_abi::{errno, EndState, Mode, Priority, RecordHead};

/// Why a record could not be re-run at all.
#[derive(Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// The token streams are not the ones the record names.
    Streams,
    /// The request was not deterministic, so nothing pins its tokens.
    NotDeterministic,
    /// The record was computed with another kernel set than those of this engine.
    KernelSet(u32),
    /// The engine refused the re-run, with this errno.
    Refused(i32),
    Io(IoError),
}

impl Engine {
    /// The session that holds `request`, while one does.
    pub fn session_of(&self, request: u64) -> Option<u64> {
        let holds = |s: &&super::Session| s.request.as_ref().is_some_and(|r| r.id == request);
        self.sessions.iter().find(holds).map(|s| s.id)
    }

    /// The record of a finished request whose session still holds it: until
    /// the next submit of the session.
    pub fn record(&self, request: u64) -> Result<(RecordHead, Vec<u32>, Vec<u32>), i32> {
        let receipt = self.receipt(request)?;
        let (s, r) = self
            .sessions
            .iter()
            .find_map(|s| {
                s.request.as_ref().filter(|r| r.id == request && !r.running()).map(|r| (s, r))
            })
            .ok_or(errno::ENOENT)?;
        let n_context = r.start_position as usize + r.n_input as usize;
        let context = s.context.get(..n_context).ok_or(errno::ENOENT)?.to_vec();
        Ok((RecordHead::new(receipt, KERNEL_SET, &context), context, r.produced.clone()))
    }
}

/// Re-runs a record on `runner`, a model whose config is `cfg`: a match,
/// or the index of the first output token that differs.
pub fn replay(
    runner: &mut dyn Runner,
    cfg: Config,
    head: &RecordHead,
    context: &[u32],
    output: &[u32],
) -> Result<Verdict, ReplayError> {
    let r = &head.receipt;
    if !head.holds(context, output) {
        return Err(ReplayError::Streams);
    }
    if head.kernel_set != KERNEL_SET {
        return Err(ReplayError::KernelSet(head.kernel_set));
    }
    if r.mode != Mode::Deterministic {
        return Err(ReplayError::NotDeterministic);
    }
    let id = ModelId {
        sha256: r.model_sha256,
        cpu_class: r.cpu_class,
        engine_version: r.engine_version,
    };
    let mut e = Engine::new(cfg, id);
    let spec = SessionSpec {
        priority: Priority::Wave,
        mode: r.mode,
        seed: r.seed,
        kv_bits: r.kv_bits,
        prefix: [0; 32],
        draft_k: 0,
    };
    let s = e.open_session(spec).map_err(ReplayError::Refused)?;
    let ask = Submission {
        input: context,
        stop: &[],
        max_new: r.n_output,
        temperature_16: r.temperature_16,
        top_k: r.top_k,
        top_p_16: r.top_p_16,
    };
    e.submit(s, ask).map_err(ReplayError::Refused)?;
    let mut made = Vec::new();
    loop {
        e.step(runner, None, 1).map_err(ReplayError::Io)?;
        let (tokens, _, state, _) = e.poll(s, usize::MAX).map_err(ReplayError::Refused)?;
        made.extend(tokens);
        if state != EndState::Running {
            break;
        }
    }
    Ok(first_divergence(output, &made).map_or(Verdict::Match, Verdict::Diverges))
}
