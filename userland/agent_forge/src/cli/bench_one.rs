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
//! One project of the benchmark: run, or taken up again from its log, then
//! graded on its own from its shipped package, and its result kept beside it.

use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::bench::{grade, tokens, BenchProject, Entry};
use crate::engine::Engines;
use crate::forge::{resume_project, run_project, Config, Order};
use crate::purse::HostKeyring;
use crate::tree::{clear, Tree};

/// One project run and graded. The sealed tests of the benchmark count as approved
/// by their author, with the key `approver`.
pub fn one(
    llama: &mut Engines,
    cfg: &Config,
    p: &BenchProject,
    dir: &Path,
    approver: [u8; 32],
    resume: bool,
    keyring: &mut HostKeyring,
) -> Result<Entry, String> {
    // A run an interrupted pass left is taken up when asked; otherwise it
    // is replaced whole.
    let resume = resume && dir.join("log.ntge").exists();
    if !resume {
        clear(dir).map_err(|e| e.to_string())?;
    }
    let (since, before) = (Instant::now(), llama.tide.spent());
    let order = Order {
        project: &p.name,
        prompt: &p.prompt,
        seals: &p.seals,
        approver,
        base: &Tree::default(),
    };
    let outcome = match resume {
        true => resume_project(llama, keyring, cfg, dir, &order),
        false => run_project(llama, keyring, cfg, dir, &order),
    };
    let (passed, sealed) = grade(dir, &p.seals, &cfg.tools)?;
    let mut e = Entry {
        name: p.name.clone(),
        tier: p.tier,
        shipped: false,
        passed,
        sealed,
        tasks: 0,
        merged: 0,
        planned: false,
        tokens: 0,
        wall_s: since.elapsed().as_secs(),
        error: None,
        spent: llama.tide.spent().since(before),
    };
    match outcome {
        Ok(o) => {
            (e.shipped, e.tasks, e.merged, e.planned) = (o.shipped, o.tasks, o.merged, o.planned);
            e.tokens += o.planner_tokens;
        }
        Err(why) => e.error = Some(why.to_string()),
    }
    match tokens(dir) {
        Ok(t) => e.tokens += t,
        Err(why) => {
            let unread = format!("the run's log does not read back: {why}");
            e.error = Some(e.error.take().map_or(unread.clone(), |x| format!("{x}; {unread}")));
        }
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("result.json"), e.json().to_string()).map_err(|e| e.to_string())?;
    Ok(e)
}
