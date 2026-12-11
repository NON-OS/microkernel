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
//! The call of the jury: an inference record re-run on an open model of the
//! digest it names, in a fresh deterministic session beside nothing, and
//! the verdict replied and written to the event log (`engine_replay`).
//! The re-run holds the service until it ends; a jury asks for it, a
//! the sessions of model wait the length of a record.

use super::dispatch::{done, only, reply};
use super::{Host, Service};
use crate::engine::events::{Replayed, REPLAY_KIND};
use crate::engine::stats::SOURCE;
use crate::engine::{replay, ReplayError, Verdict};
use crate::kernels::KERNEL_SET;
use alloc::vec::Vec;
use tide_abi::{errno, Op, Reader, ReplayCall, ReplayVerdict, WireError};

impl Service {
    pub(super) fn replay(
        &mut self,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let call: ReplayCall = only(r)?;
        let head = call.head;
        let context: Vec<u32> =
            r.tokens(head.n_context).map_err(WireError::errno)?.iter().collect();
        let output: Vec<u32> =
            r.tokens(head.receipt.n_output).map_err(WireError::errno)?.iter().collect();
        done(r)?;
        let handle = u32::try_from(call.model).map_err(|_| errno::ENOENT)?;
        let m = self.models.iter().find(|m| m.handle == handle).ok_or(errno::ENOENT)?;
        if m.engine.model_sha256() != head.receipt.model_sha256 {
            return Err(errno::EINVAL);
        }
        let (cfg, cpu_class) = (m.engine.cfg, m.engine.cpu_class());
        let (runner, _) = host.runners(handle, 0);
        let runner = runner.ok_or(errno::ENOENT)?;
        let verdict = replay(runner, cfg, &head, &context, &output).map_err(|e| match e {
            ReplayError::Streams | ReplayError::NotDeterministic => errno::EINVAL,
            ReplayError::KernelSet(_) => errno::ENOSYS,
            ReplayError::Refused(n) => n,
            ReplayError::Io(_) => errno::EIO,
        })?;
        let tokens = output.len().min(u32::MAX as usize) as u32;
        let done = Replayed {
            record: head.digest(),
            cpu_class: cpu_class as u32,
            kernel_set: KERNEL_SET,
            tokens,
            verdict,
        };
        host.log(REPLAY_KIND, SOURCE, &done.body());
        let first_diverging = match verdict {
            Verdict::Match => tokens,
            Verdict::Diverges(at) => (at as u32).min(tokens),
        };
        let matched = verdict == Verdict::Match;
        reply(out, Op::Replay, &ReplayVerdict { matched, first_diverging, tokens }, &[])
    }
}
