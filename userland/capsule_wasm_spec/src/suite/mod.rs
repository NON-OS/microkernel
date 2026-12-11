// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One .json of the suite run as run-spec-test.py runs it: :init, each module
//! loaded, each invoke judged; the assert_invalid family not run, as there.

use crate::json::Json;
use crate::repl::Repl;

#[derive(Default)]
pub struct Stats {
    pub run: u32,
    pub ok: u32,
    pub skipped: u32,
}

/// Run one file; `log` takes each spec-test.log line.
pub fn run(
    doc: &Json,
    modules: &dyn Fn(&str) -> Option<Vec<u8>>,
    repl: &mut Repl,
    stats: &mut Stats,
    log: &mut dyn FnMut(String),
) {
    let wast = doc.text("source_filename").rsplit('/').next().unwrap_or("").to_string();
    let mut module = String::new();
    let _ = repl.init();
    for cmd in doc.get("commands").map(Json::items).unwrap_or(&[]) {
        let source = format!("{wast}:{}", cmd.get("line").and_then(Json::int).unwrap_or(0));
        let kind = cmd.text("type");
        match kind {
            "module" => {
                module = cmd.text("filename").to_string();
                let loaded = modules(&module).map(|m| repl.load(&m));
                if let Some(Ok(said)) = loaded.filter(|r| r.as_ref().is_ok_and(|s| !s.is_empty())) {
                    log(format!("Warning: {said}"));
                }
                continue;
            }
            "assert_invalid" | "assert_malformed" | "assert_uninstantiable" => continue,
            _ => {}
        }
        let Some(want) = want(kind, cmd) else {
            skipped(stats, log, format!("{source} ('{kind}' not implemented)"));
            continue;
        };
        let Some(action) = cmd.get("action") else { continue };
        match action.text("type") {
            "invoke" if !action.text("module").is_empty() => {
                skipped(stats, log, format!("{source} (invoke in module)"))
            }
            "invoke" => invoke(
                &Call { source: &source, module: &module, action, want: &want },
                repl,
                stats,
                log,
            ),
            other => skipped(stats, log, format!("{source} (unknown action type '{other}')")),
        }
    }
}

fn skipped(stats: &mut Stats, log: &mut dyn FnMut(String), why: String) {
    stats.skipped += 1;
    log(format!("Warning: Skipped {why}"));
}

mod blacklist;
mod invoke;
mod want;
#[cfg(test)]
pub(crate) use blacklist::glob;
use invoke::{invoke, Call};
use want::want;
