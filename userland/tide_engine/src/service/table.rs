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
//! The tables of the service: open models with their engines, and the sessions
//! the ABI names, each the session of one engine.

use crate::engine::agents::Seen;
use crate::engine::stats::Meter;
use crate::engine::Engine;
use alloc::vec::Vec;
use tide_abi::errno;

pub(super) struct Model {
    pub handle: u32,
    /// The process that opened it: only it closes the model, and the model
    /// is closed once that process has exited and nothing uses it.
    pub owner: u32,
    pub engine: Engine,
    /// The handle of the draft attached to the engine, or 0.
    pub draft: u32,
    pub meter: Meter,
    /// What each agent had made at the last stats window.
    pub seen: Seen,
}

/// An ABI session: its id, the process that opened it, the handle of its model,
/// and its id in that engine.
#[derive(Clone, Copy)]
pub(super) struct Named {
    pub id: u64,
    pub owner: u32,
    pub model: u32,
    pub local: u64,
}

pub struct Service {
    pub(super) models: Vec<Model>,
    pub(super) sessions: Vec<Named>,
    next_handle: u32,
    next_session: u64,
}

impl Default for Service {
    fn default() -> Service {
        Service { models: Vec::new(), sessions: Vec::new(), next_handle: 1, next_session: 1 }
    }
}

impl Service {
    pub(super) fn new_handle(&mut self) -> u32 {
        let h = self.next_handle;
        self.next_handle += 1;
        h
    }

    pub(super) fn session_id(&mut self) -> u64 {
        let s = self.next_session;
        self.next_session += 1;
        s
    }

    pub(super) fn model(&mut self, handle: u32) -> Result<&mut Model, i32> {
        self.models.iter_mut().find(|m| m.handle == handle).ok_or(errno::ENOENT)
    }

    /// The model `handle` as `caller` may use it: only the process that
    /// opened it does. Anyone else is answered as for a model that is not
    /// open, so trying handles learns nothing.
    pub(super) fn model_of(&mut self, handle: u32, caller: u32) -> Result<&mut Model, i32> {
        let mine = |m: &&mut Model| m.handle == handle && m.owner == caller;
        self.models.iter_mut().find(mine).ok_or(errno::ENOENT)
    }

    /// The session `id` as `caller` may name it: only the process that
    /// opened it does. Anyone else is answered as for a session that does
    /// not exist, so trying ids learns nothing.
    pub(super) fn named(&self, id: u64, caller: u32) -> Result<Named, i32> {
        let mine = |s: &&Named| s.id == id && s.owner == caller;
        self.sessions.iter().find(mine).copied().ok_or(errno::ENOENT)
    }

    /// The engine `caller` session `id` lives on, and its id there.
    pub(super) fn engine_of(&mut self, id: u64, caller: u32) -> Result<(&mut Engine, u64), i32> {
        let n = self.named(id, caller)?;
        Ok((&mut self.model(n.model)?.engine, n.local))
    }
}
