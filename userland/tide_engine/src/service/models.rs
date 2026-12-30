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
//! open_model, close_model and put_prefix.

use super::dispatch::{done, only, reply};
use super::table::Model;
use super::{Host, Service};
use crate::engine::agents::Seen;
use crate::engine::stats::Meter;
use alloc::vec::Vec;
use tide_abi::{
    errno, Handle, KvBits, ModelInfo, Op, OpenModel, Prefix, PutPrefix, Reader, WireError,
};

impl Service {
    pub(super) fn open_model(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: OpenModel = only(r)?;
        done(r)?;
        // The models of an opener that has exited leave first, so the room
        // they took is the room of this one.
        self.reap(host);
        let handle = self.new_handle();
        let (info, engine) = host.open_model(handle, &req)?;
        let meter = Meter::new(host.now_ms(), &engine);
        let model = Model { handle, owner: caller, engine, draft: 0, meter, seen: Seen::default() };
        self.models.push(model);
        reply(out, Op::OpenModel, &ModelInfo { handle, ..info }, &[])
    }

    pub(super) fn close_model(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let h: Handle = only(r)?;
        done(r)?;
        let handle = u32::try_from(h.id).map_err(|_| errno::EINVAL)?;
        self.this_start(handle)?;
        // Another process is answered as for a model that is not open.
        let at = self
            .models
            .iter()
            .position(|m| m.handle == handle && m.owner == caller)
            .ok_or(errno::ENOENT)?;
        let in_use = self.sessions.iter().any(|s| s.model == handle)
            || self.models.iter().any(|m| m.draft == handle);
        if in_use {
            return Err(errno::EBUSY);
        }
        self.models.remove(at);
        host.close_model(handle);
        reply(out, Op::CloseModel, &h, &[])
    }

    /// Runs the prefix at the 4-bit width, the one agents run at; another
    /// width is computed when a session at it opens on the prefix.
    pub(super) fn put_prefix(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: PutPrefix = only(r)?;
        let tokens: Vec<u32> = r.tokens(req.n_tokens).map_err(WireError::errno)?.iter().collect();
        done(r)?;
        let model = self.model_of(req.model, caller)?;
        let (runner, _) = host.runners(req.model, 0);
        let runner = runner.ok_or(errno::ENOENT)?;
        let (id, kv_bytes) = model.engine.put_prefix(runner, &tokens, KvBits::Q4)?;
        reply(out, Op::PutPrefix, &Prefix { id, kv_bytes }, &[])
    }
}
