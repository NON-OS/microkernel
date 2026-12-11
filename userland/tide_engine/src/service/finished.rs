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
//! What the service answers about finished work: the receipt of a request,
//! its inference record, and the engines' counters.

use super::dispatch::{done, only, reply};
use super::requests::LOCAL_BITS;
use super::table::Named;
use super::{Host, Service};
use tide_abi::{errno, Handle, Op, Reader, Status};

impl Service {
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
