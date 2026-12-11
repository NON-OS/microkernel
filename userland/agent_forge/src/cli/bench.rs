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
use std::time::Instant;

use agent_graph::encode::graph_hash;
use agent_graph::event::read_log;
use agent_graph::replay::Project;
use agent_graph::{parse, Unit};

use super::args::Args;
use super::run::{config, engine};
use crate::bench::{grade, projects, summary, BenchProject, Entry};
use crate::engine::Engines;
use crate::forge::{run_project, Config, Order};
use crate::purse::HostKeyring;
use crate::tree::Tree;

pub fn bench(a: &Args, suite: &Path, runs: &Path) -> Result<String, String> {
    let approver = agent_graph::hash::unhex(a.need("approver")?.as_bytes())
        .ok_or("--approver is a 64-digit hex key")?;
    let only: Vec<&str> = a.get("only").map(|o| o.split(',').collect()).unwrap_or_default();
    let cfg = config(a)?;
    let mut llama = engine(a)?;
    let mut entries = Vec::new();
    for p in projects(suite)? {
        if !only.is_empty() && !only.iter().any(|o| p.name.starts_with(o)) {
            continue;
        }
        let dir = runs.join(&p.name);
        let kept = fs::read_to_string(dir.join("result.json")).ok();
        let entry = match kept
            .and_then(|k| serde_json::from_str(&k).ok())
            .and_then(|v| Entry::from_json(&v))
        {
            Some(e) if a.get("resume") == Some("on") => e,
            _ => one(&mut llama, &cfg, &p, &dir, approver)?,
        };
        eprintln!(
            "{} tier {} autonomous {} ({}/{} sealed)",
            entry.name,
            entry.tier,
            entry.autonomous(),
            entry.passed,
            entry.sealed
        );
        entries.push(entry);
    }
    let engine_name = cfg.models.join(" / ");
    let (json, text) = summary(&entries, &engine_name);
    let lines: String = entries.iter().map(|e| e.json().to_string() + "\n").collect();
    fs::write(runs.join("results.jsonl"), lines).map_err(|e| e.to_string())?;
    fs::write(runs.join("summary.json"), json.to_string()).map_err(|e| e.to_string())?;
    fs::write(runs.join("summary.txt"), &text).map_err(|e| e.to_string())?;
    Ok(text)
}

/// One project run and graded. The owner of the benchmark approved its sealed
/// tests when they wrote it, with the key `approver`.
fn one(
    llama: &mut Engines,
    cfg: &Config,
    p: &BenchProject,
    dir: &Path,
    approver: [u8; 32],
) -> Result<Entry, String> {
    // A run left by an earlier pass is replaced whole.
    let _ = fs::remove_dir_all(dir);
    let since = Instant::now();
    let order = Order {
        project: &p.name,
        prompt: &p.prompt,
        seals: &p.seals,
        approver,
        base: &Tree::default(),
    };
    let outcome = run_project(llama, &mut HostKeyring::default(), cfg, dir, &order);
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
        tokens: tokens(dir),
        wall_s: since.elapsed().as_secs(),
        error: None,
    };
    match outcome {
        Ok(o) => {
            (e.shipped, e.tasks, e.merged, e.planned) = (o.shipped, o.tasks, o.merged, o.planned);
            e.tokens += o.planner_tokens;
        }
        Err(why) => e.error = Some(why.to_string()),
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("result.json"), e.json().to_string()).map_err(|e| e.to_string())?;
    Ok(e)
}

/// The tokens the tasks of the run used, from its log.
fn tokens(dir: &Path) -> u64 {
    let (Ok(text), Ok(log)) = (fs::read(dir.join("graph.txt")), fs::read(dir.join("log.ntge")))
    else {
        return 0;
    };
    let Ok(g) = parse(&text) else { return 0 };
    let Ok(records) = read_log(graph_hash(&g), &log) else { return 0 };
    Project::replay(&g, &records)
        .map(|p| p.runs.iter().map(|r| r.used.get(Unit::Tokens)).sum())
        .unwrap_or(0)
}
