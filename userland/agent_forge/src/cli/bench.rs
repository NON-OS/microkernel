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

//! `forge bench <benchmark> <runs>`: every project run with no help, one
//! after another on one engine, each graded on its own; a result per
//! project in its run folder, and the summary beside them.

use std::fs;
use std::path::Path;

use super::approver::approver;
use super::args::Args;
use super::bench_one::one;
use super::config::config;
use super::machine::keyring;
use super::pins::{check_pins, ids, keep_pins, pins};
use super::run::engine;
use crate::bench::{projects, summary, Entry};

pub fn bench(a: &Args, suite: &Path, runs: &Path) -> Result<String, String> {
    let approver = approver(a)?;
    let only: Vec<&str> = a.get("only").map(|o| o.split(',').collect()).unwrap_or_default();
    let cfg = config(a)?;
    let mut llama = engine(a)?;
    // Hashed once: the folder of each project keeps the same lock.
    let pinned = pins(a, &cfg.models, cfg.coder_up.as_deref())?;
    let models = ids(&pinned);
    let mut entries = Vec::new();
    for p in projects(suite)? {
        if !only.is_empty() && !only.iter().any(|o| p.name.starts_with(o)) {
            continue;
        }
        let dir = runs.join(&p.name);
        let resume = a.get("resume") == Some("on");
        if resume {
            check_pins(&dir, &pinned)?;
        }
        let entry = match resume.then(|| kept(&dir)).transpose()?.flatten() {
            Some(e) => e,
            None => one(&mut llama, &cfg, &p, &dir, approver, resume, &mut keyring(a)?)?,
        };
        keep_pins(&dir, &pinned)?;
        eprintln!(
            "{} tier {} autonomous {} ({}/{} sealed) {models}",
            entry.name,
            entry.tier,
            entry.autonomous(),
            entry.passed,
            entry.sealed
        );
        entries.push(entry);
    }
    let (json, text) = summary(&entries, &models);
    let line = |e: &Entry| {
        let mut j = e.json();
        j["models"] = models.clone().into();
        j.to_string() + "\n"
    };
    let lines: String = entries.iter().map(line).collect();
    // No project run, none made the folder: the summary still has a place.
    fs::create_dir_all(runs).map_err(|e| format!("{}: {e}", runs.display()))?;
    fs::write(runs.join("results.jsonl"), lines).map_err(|e| e.to_string())?;
    fs::write(runs.join("summary.json"), json.to_string()).map_err(|e| e.to_string())?;
    fs::write(runs.join("summary.txt"), &text).map_err(|e| e.to_string())?;
    Ok(text)
}

/// The result an earlier pass kept for a project: none when it kept none,
/// and an error when what it kept does not read as one.
fn kept(dir: &Path) -> Result<Option<Entry>, String> {
    let at = dir.join("result.json");
    let text = match fs::read_to_string(&at) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", at.display())),
    };
    let v = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", at.display()))?;
    Entry::from_json(&v).map(Some).ok_or(format!("{} is not a result", at.display()))
}
