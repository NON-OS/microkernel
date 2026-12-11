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

//! Which model served each role, pinned by the SHA-256 of its file (and of
//! its adapter), kept in the folder of the run as `models.lock`. Names in a
//! models file can point at other files from one day to the next; the lock
//! says what a run was made with, and a resumed run whose models are not
//! the ones it started with is refused rather than finished on others.

use std::collections::btree_map::{BTreeMap, Entry};
use std::fs;
use std::io;
use std::path::Path;

use super::args::Args;
use super::digest::digest;
use super::found::pinned;
use super::models::models_list;
use super::watch::tell;
use crate::forge::Config;

const ROLES: [&str; 4] = ["planner", "coder", "tester", "reviewer"];

/// One line per role: `<role> <model> <engine> <file sha256> <adapter sha256 or ->`,
/// and a `coder-up` line for the coder a repeated failure escalates to.
pub fn pins(a: &Args, models: &[String; 4], up: Option<&str>) -> Result<String, String> {
    let list = models_list(a)?;
    let lines: Vec<Vec<&str>> = (list.lines())
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split_whitespace().collect())
        .collect();
    let mut out = String::new();
    // Each file is hashed once, however many roles ask it.
    let mut hashed: BTreeMap<&str, String> = BTreeMap::new();
    let up = up.map(|m| ("coder-up", m));
    for (role, model) in ROLES.iter().copied().zip(models.iter().map(String::as_str)).chain(up) {
        let line = lines
            .iter()
            .find(|l| l.first() == Some(&model))
            .ok_or(format!("the {role}'s model {model} is not in the models file"))?;
        let (engine, file, adapter) = match line.as_slice() {
            [_, "tide", path] => ("tide", *path, None),
            [_, path] => ("llama", *path, None),
            [_, path, lora] => ("llama", *path, Some(*lora)),
            _ => {
                return Err(format!("a models line is <name> <file> [<lora>]: {}", line.join(" ")))
            }
        };
        let adapter = match adapter {
            Some(p) => digest(Path::new(p))?,
            None => "-".into(),
        };
        let sha = match hashed.entry(file) {
            Entry::Occupied(e) => e.get().clone(),
            Entry::Vacant(e) => {
                // Reading a model whole takes a while; say what the wait is.
                tell(a, &format!("checking the file of {model} against its SHA-256"));
                e.insert(digest(Path::new(file))?).clone()
            }
        };
        out.push_str(&format!("{role} {model} {engine} {sha} {adapter}\n"));
    }
    // A shipped model was found by its size; it is taken by its digest.
    if a.get("models").is_none() {
        pinned(&out)?;
    }
    Ok(out)
}

/// The config with its model files pinned, and the lock that pins them.
pub fn locked(a: &Args, mut cfg: Config) -> Result<(Config, String), String> {
    let lock = pins(a, &cfg.models, cfg.coder_up.as_deref())?;
    cfg.pins = Some(lock.clone());
    Ok((cfg, lock))
}

/// The models of a lock in one line, the model of each role with the start of
/// the SHA-256 that is its id (abi/engine.toml names a model by it):
/// `planner=<model>@<12 hex> coder=...`.
pub fn ids(pins: &str) -> String {
    let id = |l: &str| match l.split_whitespace().collect::<Vec<_>>().as_slice() {
        [role, model, _, sha, ..] => format!("{role}={model}@{}", &sha[..sha.len().min(12)]),
        _ => l.to_string(),
    };
    pins.lines().map(id).collect::<Vec<_>>().join(" ")
}

/// Refuses to go on with a run made with other models than `pins`.
pub fn check_pins(dir: &Path, pins: &str) -> Result<(), String> {
    match fs::read_to_string(dir.join("models.lock")) {
        Ok(kept) if kept == pins => Ok(()),
        Ok(kept) => {
            Err(format!("{} was made with other models:\n{kept}not with:\n{pins}", dir.display()))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", dir.join("models.lock").display())),
    }
}

/// Checks the lock of a resumed run, then writes it.
pub fn lock(dir: &Path, pins: &str, resume: bool) -> Result<(), String> {
    if resume {
        check_pins(dir, pins)?;
    }
    keep_pins(dir, pins)
}

/// Writes the lock into the folder of the run.
pub fn keep_pins(dir: &Path, pins: &str) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("models.lock"), pins).map_err(|e| e.to_string())
}
