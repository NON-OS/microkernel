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
//! The host of the engine service calls answered in the capsule: models opened
//! and closed, their runners, the vault, the clock, the log and whether a
//! the owner of the session still runs.

use super::{open, TideHost};
use tide_abi::{ModelInfo, OpenModel};
use tide_engine::engine::{Engine, Runner, Vault};
use tide_engine::service::Host;

impl Host for TideHost {
    fn open_model(&mut self, handle: u32, req: &OpenModel) -> Result<(ModelInfo, Engine), i32> {
        let room = self.budget.saturating_sub(self.held());
        let (opened, info, engine) = open::open(handle, req, room, self.class)?;
        self.models.push(opened);
        Ok((info, engine))
    }

    fn close_model(&mut self, handle: u32) {
        self.models.retain(|m| m.handle != handle);
    }

    fn runners(
        &mut self,
        model: u32,
        draft: u32,
    ) -> (Option<&mut dyn Runner>, Option<&mut dyn Runner>) {
        let (mut m, mut d): (Option<&mut dyn Runner>, Option<&mut dyn Runner>) = (None, None);
        for o in self.models.iter_mut() {
            if o.handle == model {
                m = Some(o.runner.as_mut());
            } else if o.handle == draft {
                d = Some(o.runner.as_mut());
            }
        }
        (m, d)
    }

    fn same_vocab(&self, a: u32, b: u32) -> bool {
        let vocab = |h: u32| self.models.iter().find(|m| m.handle == h).map(|m| m.vocab);
        vocab(a).is_some() && vocab(a) == vocab(b)
    }

    fn vault(&mut self) -> &mut dyn Vault {
        &mut self.vault
    }

    /// Milliseconds since boot: the stats need intervals, and the
    /// monotonic clock has them from the first instant, where the wall
    /// clock may not be set yet.
    fn now_ms(&self) -> u64 {
        nonos_libc::mk_uptime_ms().max(0) as u64
    }

    fn describe(&self, handle: u32) -> (&str, u32) {
        self.models.iter().find(|m| m.handle == handle).map_or(("", 0), |m| (m.tier, m.mib))
    }

    fn log(&mut self, kind: u16, source: u16, body: &[u8]) {
        crate::stats::line(kind, source, body);
    }

    fn alive(&self, pid: u32) -> bool {
        nonos_libc::mk_pid_alive(pid)
    }

    /// The text of an agent as the tokens of the model, with the vocabulary
    /// read from its own file at open: the agent holds none of its files.
    #[cfg(feature = "gate")]
    fn tokenize(
        &self,
        model: u32,
        text: &str,
        chat: bool,
    ) -> Result<(alloc::vec::Vec<u32>, alloc::vec::Vec<u32>), i32> {
        let v = self.words(model).ok_or(tide_abi::errno::ENOSYS)?;
        Ok(match chat {
            true => agent_tokens::chat(v, &[("user", text)]),
            false => (v.plain(text), alloc::vec::Vec::new()),
        })
    }

    /// The bytes of tokens of the model, its special tokens left out.
    #[cfg(feature = "gate")]
    fn detokenize(&self, model: u32, ids: &[u32]) -> Result<alloc::vec::Vec<u8>, i32> {
        let v = self.words(model).ok_or(tide_abi::errno::ENOSYS)?;
        let plain: alloc::vec::Vec<u32> =
            ids.iter().copied().filter(|i| !v.is_special(*i)).collect();
        Ok(v.decode(&plain))
    }
}
