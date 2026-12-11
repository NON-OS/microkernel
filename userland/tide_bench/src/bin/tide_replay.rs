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
//! tide-replay MODEL RECORD... [--class CLASS] [--streamed]: re-runs each
//! inference record on MODEL, on the CPU class named (the best by default),
//! and says whether its output is the record or the first token where it
//! is not, then the determinism rate: the records that re-ran byte for byte
//! out of those given. A record names the model by digest; MODEL must be
//! that file.

use std::path::Path;
use tide_bench::{class_named, records, Loaded, Streamed as Open, Threads};
use tide_engine::engine::{replay, Resident, Runner, Streamed, Verdict};
use tide_engine::forward::Ctx;
use tide_engine::model::{Config, Resident as Whole};
use tide_engine::tide::{Hooks, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-replay: {why}");
    std::process::exit(1)
}

/// The records that re-ran to their own output.
fn check(runner: &mut dyn Runner, cfg: Config, model: [u8; 32], files: &[String]) -> usize {
    let mut matched = 0;
    for f in files {
        let bytes = std::fs::read(f).unwrap_or_else(|e| fail(format!("{f}: {e}")));
        let (head, context, output) =
            records::decode(&bytes).unwrap_or_else(|e| fail(format!("{f}: {e}")));
        let digest: String = head.digest()[..8].iter().map(|b| format!("{b:02x}")).collect();
        if head.receipt.model_sha256 != model {
            println!("{f}: {digest} FAILED: it names another model");
            continue;
        }
        match replay(runner, cfg, &head, &context, &output) {
            Ok(Verdict::Match) => {
                println!("{f}: {digest} re-ran to the same {} tokens", output.len());
                matched += 1;
            }
            Ok(Verdict::Diverges(at)) => {
                println!("{f}: {digest} FAILED: the re-run differs from token {at}")
            }
            Err(e) => println!("{f}: {digest} FAILED: {e:?}"),
        }
    }
    matched
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name);
    let class = flag("--class").and_then(|i| args.get(i + 1));
    let streamed = flag("--streamed").is_some();
    let files: Vec<String> = args
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(i, a)| !a.starts_with("--") && Some(i - 1) != flag("--class"))
        .map(|(_, a)| a.clone())
        .collect();
    if args.is_empty() || files.is_empty() {
        eprintln!("usage: tide-replay MODEL RECORD... [--class CLASS] [--streamed]");
        std::process::exit(2);
    }
    let k = match class {
        None => tide_bench::best(),
        Some(c) => class_named(c)
            .and_then(tide_bench::table)
            .unwrap_or_else(|| fail(format!("{c}: no such class here"))),
    };
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let path = Path::new(&args[0]);
    let model = records::file_sha256(path).unwrap_or_else(|e| fail(e));
    let matched = if streamed {
        let (cfg, refs, plan, mut io) = Open::open(path).unwrap_or_else(|e| fail(e));
        let tide = Tide {
            pool: &pool,
            kernels: k,
            cfg: &cfg,
            refs: &refs,
            plan: &plan,
            hooks: Hooks::default(),
        };
        check(&mut Streamed { tide, io: &mut io }, cfg, model, &files)
    } else {
        let m = Loaded::open(path).unwrap_or_else(|e| fail(e));
        let store = Whole { file: &m.file };
        let cx = Ctx { pool: &pool, kernels: k, store: &store, cfg: &m.cfg, refs: &m.refs };
        check(&mut Resident::new(cx), m.cfg, model, &files)
    };
    println!(
        "class {:?}: determinism rate {matched} of {} records re-ran byte for byte",
        k.class,
        files.len()
    );
    std::process::exit(if matched == files.len() { 0 } else { 1 });
}
