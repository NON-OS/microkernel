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
//! tide-det MODEL SESSIONS TOKENS [CLASS [streamed]]: the receipts of
//! SESSIONS deterministic sessions, each sampling TOKENS tokens at
//! temperature 0.7, top-k 40 and top-p 0.9 with its own seed, on the CPU
//! class named (the preferred one by default), the model resident or, with
//! "streamed", riding the tide. Prints each receipt digest and one digest
//! over them all, which two runs share exactly when every receipt agrees,
//! and one over the outputs alone, which runs on other classes share too.
//! With RECORDS, a directory, the inference record of each request is written
//! there as record-N.bin, for tide-replay to check.

use nonos_hash::Sha256;
use std::path::Path;
use tide_abi::{KvBits, Mode, Priority, Receipt};
use tide_bench::{class_named, prompts, Loaded, Streamed as Open, Threads};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, SessionSpec, Streamed, Submission};
use tide_engine::forward::Ctx;
use tide_engine::kernels::Kernels;
use tide_engine::model::Resident as Whole;
use tide_engine::tide::{Hooks, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-det: {why}");
    std::process::exit(1)
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// Each request receipt, and its inference record as the bytes of a file.
fn run(e: &mut Engine, runner: &mut dyn Runner, n: usize, want: u32) -> Vec<(Receipt, Vec<u8>)> {
    let (_, tokens, last) = prompts::prefill(n);
    let mut start = 0;
    let mut asked = Vec::new();
    for (i, end) in last.into_iter().enumerate() {
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: i as u64 + 1,
            kv_bits: KvBits::F16,
            prefix: [0; 32],
            draft_k: 0,
        };
        let s = e.open_session(spec).unwrap_or_else(|e| fail(format!("session {e}")));
        let ask = Submission {
            input: &tokens[start..=end],
            stop: &[],
            max_new: want,
            temperature_16: 45_875,
            top_k: 40,
            top_p_16: 58_982,
        };
        asked.push(e.submit(s, ask).unwrap_or_else(|e| fail(format!("submit {e}"))));
        start = end + 1;
    }
    while e.step(runner, None, n).unwrap_or_else(|e| fail(format!("{e:?}"))) > 0 {}
    let record = |r: u64| {
        let (head, context, output) = e.record(r).unwrap_or_else(|e| fail(format!("record {e}")));
        (
            head.receipt,
            tide_bench::records::encode(&head, &context, &output).unwrap_or_else(|e| fail(e)),
        )
    };
    asked.iter().map(|r| record(*r)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: tide-det MODEL SESSIONS TOKENS [CLASS [streamed|resident [RECORDS]]]");
        std::process::exit(2);
    }
    let path = Path::new(&args[1]);
    let n: usize = args[2].parse().unwrap_or_else(|_| fail(format!("{}: not a number", args[2])));
    let want: u32 = args[3].parse().unwrap_or_else(|_| fail(format!("{}: not a number", args[3])));
    let k: &Kernels = match args.get(4) {
        None => tide_bench::best(),
        Some(c) => class_named(c)
            .and_then(tide_bench::table)
            .unwrap_or_else(|| fail(format!("{c}: no such class here"))),
    };
    let sha = tide_bench::records::file_sha256(path).unwrap_or_else(|e| fail(e));
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let digests = if args.get(5).map(String::as_str) == Some("streamed") {
        let (cfg, refs, plan, mut io) = Open::open(path).unwrap_or_else(|e| fail(e));
        let mut e =
            Engine::new(cfg, ModelId { sha256: sha, cpu_class: k.class, engine_version: 1 });
        let tide = Tide {
            pool: &pool,
            kernels: k,
            cfg: &cfg,
            refs: &refs,
            plan: &plan,
            hooks: Hooks::default(),
        };
        run(&mut e, &mut Streamed { tide, io: &mut io }, n, want)
    } else {
        let m = Loaded::open(path).unwrap_or_else(|e| fail(e));
        let store = Whole { file: &m.file };
        let mut e =
            Engine::new(m.cfg, ModelId { sha256: sha, cpu_class: k.class, engine_version: 1 });
        run(
            &mut e,
            &mut Resident::new(Ctx {
                pool: &pool,
                kernels: k,
                store: &store,
                cfg: &m.cfg,
                refs: &m.refs,
            }),
            n,
            want,
        )
    };
    println!("model {} class {:?}", hex(&sha[..8]), k.class);
    let (mut all, mut outputs) = (Sha256::new(), Sha256::new());
    if let Some(dir) = args.get(6) {
        for (i, (_, bytes)) in digests.iter().enumerate() {
            let path = Path::new(dir).join(format!("record-{i}.bin"));
            std::fs::write(&path, bytes)
                .unwrap_or_else(|e| fail(format!("{}: {e}", path.display())));
        }
    }
    for (i, (r, _)) in digests.iter().enumerate() {
        println!("receipt {i}: {} output {}", hex(&r.digest()), hex(&r.output_sha256[..8]));
        all.update(&r.digest());
        outputs.update(&r.output_sha256);
    }
    println!("all receipts: {}", hex(&all.finalize()));
    println!("all outputs: {}", hex(&outputs.finalize()));
}
