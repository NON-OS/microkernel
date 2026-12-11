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
//! The night job across the service: for every model with a draft, the
//! the answers of the target kept since the last night are taken from its engine
//! and the runner learns of its drafter from them (`Runner::learn`). The host
//! runs it while the machine is idle; nothing waits on it.

use super::{Host, Service};
use crate::adapt::Night;
use alloc::vec::Vec;

impl Service {
    /// Each night run: the handle of the target model and what came of it.
    pub fn night(&mut self, host: &mut dyn Host, seed: u64) -> Vec<(u32, Night)> {
        let pairs: Vec<(u32, u32)> =
            self.models.iter().filter(|m| m.draft != 0).map(|m| (m.handle, m.draft)).collect();
        let mut out = Vec::new();
        for (model, draft) in pairs {
            let Ok(d) = self.model(draft) else { continue };
            let sha = d.engine.model_sha256();
            let Ok(m) = self.model(model) else { continue };
            let lessons = m.engine.take_lessons();
            if lessons.is_empty() {
                continue;
            }
            let (_, runner) = host.runners(model, draft);
            if let Some(n) = runner.and_then(|r| r.learn(&lessons, seed, sha)) {
                out.push((model, n));
            }
        }
        out
    }
}
