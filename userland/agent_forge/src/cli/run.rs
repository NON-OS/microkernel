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

//! `forge run <project> <run>`: the engine the flags name, and the run.

use std::path::{Path, PathBuf};

use agent_graph::hash::{hex, unhex};

use super::approver::approver;
use super::args::Args;
use super::base::read_base;
use super::config::config;
use super::machine::keyring;
use super::models::models_list;
use super::pins::{lock, pins};
use super::project::{read_project, seal_root_of};
use super::watch::watched;
use crate::engine::{Engines, Llama, ModelFile, Tide};
use crate::forge::{resume_project, run_project, run_shown, shown, Order, Outcome};

/// The engines over the models the run lists (`models_list`), one per line:
/// `<name> <gguf>` or `<name> <gguf> <lora gguf>` for the server of llama.cpp, and
/// `<name> tide <gguf>` for Tide, the NONOS engine, in process.
pub fn engine(a: &Args) -> Result<Engines, String> {
    let list = models_list(a)?;
    let (mut served, mut tide) = (Vec::new(), Vec::new());
    for l in list.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let file = |name: &str, path: &str, lora: Option<&str>| ModelFile {
            name: name.into(),
            path: path.into(),
            lora: lora.map(PathBuf::from),
        };
        match l.split_whitespace().collect::<Vec<_>>().as_slice() {
            [name, "tide", path] => tide.push(file(name, path, None)),
            [name, path] => served.push(file(name, path, None)),
            [name, path, lora] => served.push(file(name, path, Some(lora))),
            _ => {
                return Err(format!(
                    "a models line is <name> <file> [<lora>] or <name> tide <file>: {l}"
                ))
            }
        }
    }
    let num = |k: &str, d: u32| {
        a.get(k).map_or(Ok(d), |v| v.parse().map_err(|_| format!("--{k} is a number")))
    };
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get() as u32);
    let threads = num("threads", cores)?;
    let llama = Llama::new(
        PathBuf::from(a.get("server").unwrap_or("llama-server")),
        served,
        num("port", 8191)? as u16,
        threads,
        num("context", 8192)?,
    );
    Ok(Engines { llama, tide: Tide::new(tide, threads as usize)? })
}

/// The run, once `--approve` names the seal root of the tests of the project: the
/// the one approval of user, after reading them. A project the town hall laid
/// out is built by the plan the hall showed. With `--resume on`, a run left
/// in `dir` by an interrupted forge is taken up from its log.
pub fn run(a: &Args, project: &Path, dir: &Path) -> Result<Outcome, String> {
    let (prompt, seals) = read_project(project)?;
    let base = read_base(project, a.get("repo").map(Path::new))?;
    let root = seal_root_of(&seals);
    let approved = a.need("approve").map(|h| unhex(h.as_bytes()))?;
    if approved != Some(root) {
        return Err(format!(
            "--approve is not the seal root of these tests, {}",
            String::from_utf8_lossy(&hex(&root))
        ));
    }
    let approver = approver(a)?;
    let name = project.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let cfg = watched(a, config(a)?);
    let mut engine = engine(a)?;
    let order = Order { project: &name, prompt: &prompt, seals: &seals, approver, base: &base };
    let keyring = &mut keyring(a)?;
    let resume = a.get("resume") == Some("on") && dir.join("log.ntge").exists();
    lock(dir, &pins(a, &cfg.models, cfg.coder_up.as_deref())?, resume)?;
    match (resume, shown(project)) {
        (true, _) => resume_project(&mut engine, keyring, &cfg, dir, &order),
        (false, true) => run_shown(&mut engine, keyring, &cfg, (project, dir), &order),
        (false, false) => run_project(&mut engine, keyring, &cfg, dir, &order),
    }
    .map_err(|e| e.to_string())
}
