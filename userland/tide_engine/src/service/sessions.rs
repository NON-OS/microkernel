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
use alloc::vec::Vec;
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
        // Sessions alone: the model asked for may be one a dead process
        // opened, which a session of this caller now keeps in use.
        self.reap_sessions(host);
        // The model and its draft as this caller may use them: only those
        // it opened.
        self.model_of(req.model, caller)?;
        if req.draft != 0 {
            self.model_of(req.draft, caller)?;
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

    /// Closes every session whose opener has exited, and every model such an
    /// opener left unused. Asked at each open of a model and before each wave.
    pub(super) fn reap(&mut self, host: &mut dyn Host) {
        self.reap_sessions(host);
        // The models such an opener left that no session and no other model
        // uses; one still in use waits for a later reap.
        let unused: Vec<u32> = self
            .models
            .iter()
            .filter(|m| m.owner != super::OWN && !host.alive(m.owner))
            .map(|m| m.handle)
            .filter(|&h| {
                !self.sessions.iter().any(|s| s.model == h)
                    && !self.models.iter().any(|m| m.draft == h)
            })
            .collect();
        for h in unused {
            self.models.retain(|m| m.handle != h);
            host.close_model(h);
        }
    }

    /// Closes every session whose opener has exited, freeing its cache. Those
    /// of the service (OWN) are not a process and stay. Asked at each open.
    fn reap_sessions(&mut self, host: &dyn Host) {
        let mut owners: Vec<u32> = self.sessions.iter().map(|s| s.owner).collect();
        owners.sort_unstable();
        owners.dedup();
        owners.retain(|&pid| pid != super::OWN && !host.alive(pid));
        let gone: Vec<Named> =
            self.sessions.iter().filter(|s| owners.contains(&s.owner)).copied().collect();
        for n in gone {
            // The engine holds every session the table names: its close
            // answers only ENOENT, for one it no longer has.
            if let Ok(m) = self.model(n.model) {
                m.engine.close_session(n.local).ok();
            }
            self.sessions.retain(|s| s.id != n.id);
        }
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
