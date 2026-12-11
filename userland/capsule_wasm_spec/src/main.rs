// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The WebAssembly core spec tests (release row O-R7) run on NONOS: the
//! suite from the store, each assertion sent to `wasm --repl` as wasm3
//! test/run-spec-test.py (v0.5.0) sends it and judged as it judges, so the
//! log holds against a Linux run of that driver line by line
//! (tools/nonos_wasm_spec compare). spawn_proof starts it when the store
//! carries it ([store] wasm_spec, userland/capsule_wasm_spec/run.sh).
//!
//!   wasm_spec [--exec WASM] [--bundle FILE] [--timeout SECONDS]
//!
//! Each spec-test.log line goes to stdout after LINE; START and DONE bound
//! the run. WASM is `wasm` (/capsules/wasm) by default, FILE is BUNDLE.

mod bundle;
mod json;
mod repl;
mod suite;
mod text;
mod value;
mod verdict;

#[cfg(test)]
mod tests;

use std::time::Duration;

const BUNDLE: &str = "/usr/share/wasm-spec/core.bundle";
const LINE: &str = "wasm-spec: ";

fn main() {
    let (mut exe, mut path, mut timeout) = ("wasm".to_string(), BUNDLE.to_string(), 30u64);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let v = args.next().unwrap_or_default();
        match a.as_str() {
            "--exec" => exe = v,
            "--bundle" => path = v,
            "--timeout" => timeout = v.parse().unwrap_or(timeout),
            _ => return eprintln!("wasm_spec: unknown argument {a}"),
        }
    }
    println!("NONOS wasm spec START");
    let files = match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| bundle::read(&b))
    {
        Ok(f) => f,
        Err(e) => return println!("NONOS wasm spec DONE: {path}: {e}"),
    };
    let mut repl = repl::Repl::new(&exe, Duration::from_secs(timeout));
    if let Ok(v) = repl.version() {
        println!("{v}");
    }
    let modules = |name: &str| files.iter().find(|(n, _)| n == name).map(|(_, b)| b.clone());
    let mut stats = suite::Stats::default();
    let mut log = |line: String| println!("{LINE}{line}");
    for (name, raw) in files.iter().filter(|(n, _)| n.ends_with(".json")) {
        println!("Running {name}");
        match json::parse(&String::from_utf8_lossy(raw)) {
            Ok(doc) => suite::run(&doc, &modules, &mut repl, &mut stats, &mut log),
            Err(e) => log(format!("Fatal: {name}: {e}")),
        }
    }
    let failed = stats.run - stats.ok;
    println!(
        "NONOS wasm spec DONE: {} ok of {} run, {failed} failed, {} skipped",
        stats.ok, stats.run, stats.skipped
    );
    std::process::exit(i32::from(failed > 0));
}
