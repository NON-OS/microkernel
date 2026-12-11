// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One .json of the suite run as run-spec-test.py runs it: :init, each module
//! loaded, each invoke judged; text modules and the assert_invalid family are
//! not run, and anything else is a skip with a warning, as there.

use crate::json::Json;
use crate::repl::Repl;
use crate::value::Typed;
use crate::verdict::Want;

/// the blacklist of the run-spec-test.py, matched against "source module field(args)".
const SKIPPED: [&str; 3] = [
    "float_exprs.wast:* f32.nonarithmetic_nan_bitpattern*",
    "imports.wast:*",
    "names.wast:* *.wasm \\x00*",
];

#[derive(Default)]
pub struct Stats {
    pub run: u32,
    pub ok: u32,
    pub skipped: u32,
}

/// fnmatch with `*` alone, over the whole text.
pub fn glob(pattern: &str, text: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = text.strip_prefix(first) else { return false };
    let parts: Vec<&str> = parts.collect();
    for (i, part) in parts.iter().enumerate() {
        if i + 1 == parts.len() {
            return rest.ends_with(part);
        }
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.is_empty()
}

fn typed(values: &[Json]) -> Vec<Typed> {
    values.iter().map(|v| (v.text("type").to_string(), v.text("value").to_string())).collect()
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
        let want = match kind {
            "module" => {
                module = cmd.text("filename").to_string();
                if let Some(Ok(said)) = modules(&module).map(|m| repl.load(&m)) {
                    if !said.is_empty() {
                        log(format!("Warning: {said}"));
                    }
                }
                continue;
            }
            "assert_invalid" | "assert_malformed" | "assert_uninstantiable" => continue,
            "action" => Want::Anything,
            "assert_return" => {
                Want::Values(typed(cmd.get("expected").map(Json::items).unwrap_or(&[])))
            }
            "assert_return_canonical_nan" | "assert_return_arithmetic_nan" => {
                let mut v = typed(cmd.get("expected").map(Json::items).unwrap_or(&[]));
                if let Some(first) = v.first_mut() {
                    first.1 =
                        if kind.contains("canonical") { "nan:canonical" } else { "nan:arithmetic" }
                            .into();
                }
                Want::Values(v)
            }
            "assert_trap" => Want::Trap(cmd.text("text").to_string()),
            "assert_exhaustion" => Want::Trap("stack overflow".into()),
            other => {
                skipped(stats, log, format!("{source} ('{other}' not implemented)"));
                continue;
            }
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

mod invoke;
use invoke::{invoke, Call};
