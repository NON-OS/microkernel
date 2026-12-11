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

use std::fs;
use std::path::{Path, PathBuf};

use agent_graph::hash::{hex, unhex};
use agent_graph::Unit;

use super::args::Args;
use super::base::read_base;
use super::machine::{keyring, machine};
use super::pins::{lock, pins};
use super::project::{read_project, seal_root_of};
use crate::engine::{Engines, Llama, ModelFile, Tide};
use crate::forge::{resume_project, run_project, run_shown, shown, Config, Order, Outcome};

/// The roles' models when no flag names them: DeepSeek plans and reviews,
/// Qwen codes and tests.
const ROLES: [(&str, &str); 4] = [
    ("planner", "deepseek-coder-1.3b"),
    ("coder", "qwen2.5-coder-1.5b"),
    ("tester", "qwen3-1.7b"),
    ("reviewer", "deepseek-coder-1.3b"),
];

/// The engines over the models a `--models` file lists, one per line:
/// `<name> <gguf>` or `<name> <gguf> <lora gguf>` for the server of llama.cpp, and
/// `<name> tide <gguf>` for Tide, the NONOS engine, in process.
pub fn engine(a: &Args) -> Result<Engines, String> {
    let list = fs::read_to_string(a.need("models")?).map_err(|e| e.to_string())?;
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
    let threads = num("threads", 4)?;
    let llama = Llama::new(
        PathBuf::from(a.get("server").unwrap_or("llama-server")),
        served,
        num("port", 8191)? as u16,
        threads,
        num("context", 8192)?,
    );
    Ok(Engines { llama, tide: Tide::new(tide, threads as usize)? })
}

pub fn config(a: &Args) -> Result<Config, String> {
    let models = ROLES.map(|(role, default)| a.get(role).unwrap_or(default).to_string());
    let mut cfg = Config::new(models);
    cfg.testers = a.get("testers") != Some("off");
    cfg.machine = machine(a)?;
    cfg.tools =
        a.get("tools").map(|t| t.split(',').map(PathBuf::from).collect()).unwrap_or_default();
    for (flag, unit) in
        [("attempts", Unit::Attempts), ("tokens", Unit::Tokens), ("wall", Unit::Wall)]
    {
        if let Some(v) = a.get(flag) {
            cfg.limit.set(unit, v.parse().map_err(|_| format!("--{flag} is a number"))?);
        }
    }
    Ok(cfg)
}

/// The run, once `--approve` names the seal root of the tests of the project: the
/// the one approval of owner, after reading them. A project the town hall laid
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
    let approver =
        unhex(a.need("approver")?.as_bytes()).ok_or("--approver is a 64-digit hex key")?;
    let name = project.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let cfg = config(a)?;
    let mut engine = engine(a)?;
    let order = Order { project: &name, prompt: &prompt, seals: &seals, approver, base: &base };
    let keyring = &mut keyring(a)?;
    let resume = a.get("resume") == Some("on") && dir.join("log.ntge").exists();
    lock(dir, &pins(a, &cfg.models)?, resume)?;
    match (resume, shown(project)) {
        (true, _) => resume_project(&mut engine, keyring, &cfg, dir, &order),
        (false, true) => run_shown(&mut engine, keyring, &cfg, (project, dir), &order),
        (false, false) => run_project(&mut engine, keyring, &cfg, dir, &order),
    }
    .map_err(|e| e.to_string())
}
