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
//! open_session, and the calls that name a session alone: cancel,
//! hibernate, resume and close_session.

use super::dispatch::{done, only, reply};
use super::table::Named;
use super::{Host, Service};
use crate::engine::SessionSpec;
use tide_abi::{errno, Handle, Op, OpenSession, Reader};

impl Service {
    pub(super) fn open_session(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let req: OpenSession = only(r)?;
        done(r)?;
        if req.draft != 0 {
            self.attach_draft(host, req.model, req.draft)?;
        }
        let spec = SessionSpec {
            priority: req.priority,
            mode: req.mode,
            seed: req.seed,
            kv_bits: req.kv_bits,
            prefix: req.prefix,
            draft_k: req.draft_k,
        };
        let engine = &mut self.model(req.model)?.engine;
        if req.prefix != [0; 32] && engine.open_session(spec) == Err(errno::EINVAL) {
            // Kept at another width only: compute it at this one.
            let tokens = engine.prefix_tokens(&req.prefix).ok_or(errno::ENOENT)?;
            let (runner, _) = host.runners(req.model, 0);
            engine.put_prefix(runner.ok_or(errno::ENOENT)?, &tokens, req.kv_bits)?;
        }
        let local = engine.open_session(spec)?;
        let id = self.session_id();
        self.sessions.push(Named { id, owner: caller, model: req.model, local });
        reply(out, Op::OpenSession, &Handle { id }, &[])
    }

    /// Pairs the engine of a model with a draft model before its first session;
    /// later sessions must name the same draft.
    fn attach_draft(&mut self, host: &mut dyn Host, model: u32, draft: u32) -> Result<(), i32> {
        let (dcfg, dsha) = {
            let d = &self.model(draft)?.engine;
            (d.cfg, d.model_sha256())
        };
        let same = host.same_vocab(model, draft);
        let m = self.model(model)?;
        match m.draft {
            0 => m.engine.attach_draft(dcfg, dsha, same)?,
            d if d == draft => return Ok(()),
            _ => return Err(errno::EINVAL),
        }
        m.draft = draft;
        Ok(())
    }

    pub(super) fn session_op(
        &mut self,
        caller: u32,
        host: &mut dyn Host,
        op: Op,
        r: &mut Reader,
        out: &mut [u8],
    ) -> Result<usize, i32> {
        let h: Handle = only(r)?;
        done(r)?;
        let (engine, local) = self.engine_of(h.id, caller)?;
        match op {
            Op::Cancel => engine.cancel(local)?,
            Op::Hibernate => engine.hibernate(local, host.vault())?,
            Op::Resume => engine.resume(local, host.vault())?,
            _ => {
                engine.close_session(local)?;
                self.sessions.retain(|s| s.id != h.id);
            }
        }
        reply(out, op, &h, &[])
    }
}
