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
//! The agents' tokens per second on a model, resident or riding the tide,
//! with `between` run after each layer or unit of their waves.

use crate::beside::agents;
use crate::{Loaded, Streamed as Open, Threads};
use std::path::Path;
use tide_engine::engine::{Engine, ModelId, Resident, Streamed};
use tide_engine::forward::Ctx;
use tide_engine::kernels::Kernels;
use tide_engine::model::Resident as Whole;
use tide_engine::tide::{Hooks, Tide};

/// How many agents run and how many tokens each asks.
#[derive(Clone, Copy)]
pub struct Agents {
    pub n: usize,
    pub want: u32,
}

/// `n` agents on the model at `path` each asking `want` tokens; their rate.
pub fn agents_rate(
    path: &Path,
    streamed: bool,
    pool: &Threads,
    k: &'static Kernels,
    id: ModelId,
    between: Option<&dyn Fn()>,
    Agents { n, want }: Agents,
) -> Result<f64, String> {
    if !streamed {
        let m = Loaded::open(path)?;
        let store = Whole { file: &m.file };
        let cx = Ctx { pool, kernels: k, store: &store, cfg: &m.cfg, refs: &m.refs };
        return agents(
            &mut Resident { cx, between, head: None },
            &mut Engine::new(m.cfg, id),
            n,
            want,
        );
    }
    let (cfg, refs, plan, mut io) = Open::open(path)?;
    let hooks = Hooks { between, ..Hooks::default() };
    let tide = Tide { pool, kernels: k, cfg: &cfg, refs: &refs, plan: &plan, hooks };
    agents(&mut Streamed { tide, io: &mut io }, &mut Engine::new(cfg, id), n, want)
}
