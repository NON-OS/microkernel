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
//! tide-run MODEL TOKENS N [THREADS [CLASS]]: prefills the comma-separated
//! prompt token ids, decodes N tokens greedily on the CPU class named (the
//! best this CPU runs by default), and prints them with the time each phase
//! took.

use std::path::Path;
use std::time::Instant;
use tide_bench::{class_named, Loaded, Threads};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kernels;
use tide_engine::kv::KvCache;
use tide_engine::model::Resident;
use tide_engine::sample::{sample, Sampling};

fn fail(why: String) -> ! {
    eprintln!("tide-run: {why}");
    std::process::exit(1)
}

fn number<T: std::str::FromStr>(what: &str, text: &str) -> T {
    text.trim().parse().unwrap_or_else(|_| fail(format!("{what}: not a number: {text}")))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: tide-run MODEL TOKENS N [THREADS [CLASS]]");
        std::process::exit(2);
    }
    let m = Loaded::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
    let prompt: Vec<u32> = args[2].split(',').map(|t| number("token", t)).collect();
    let n: usize = number("count", &args[3]);
    let threads =
        Threads::new(args.get(4).map_or(4, |t| number("threads", t))).unwrap_or_else(|e| fail(e));
    if prompt.is_empty() || n == 0 {
        fail("an empty prompt or a count of 0".into());
    }
    let kernels = match args.get(5) {
        None => kernels::best(),
        Some(name) => class_named(name)
            .and_then(kernels::kernels)
            .unwrap_or_else(|| fail(format!("{name}: no such class on this CPU"))),
    };
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &threads, kernels, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut kvs = [KvCache::new(&m.cfg)];

    let t0 = Instant::now();
    let rows: Vec<Row> = (0..prompt.len()).map(|pos| Row { slot: 0, pos }).collect();
    let h = forward(cx, &rows, &prompt, &mut kvs);
    let last = &h[(prompt.len() - 1) * m.cfg.n_embd..];
    let mut token = sample(&logits(cx, last), &Sampling::GREEDY, prompt.len() as u64);
    let prefill = t0.elapsed();

    let t1 = Instant::now();
    let mut out = vec![token];
    for pos in prompt.len()..prompt.len() + n - 1 {
        let h = forward(cx, &[Row { slot: 0, pos }], &[token], &mut kvs);
        token = sample(&logits(cx, &h), &Sampling::GREEDY, pos as u64 + 1);
        out.push(token);
    }
    let decode = t1.elapsed();
    let ids: Vec<String> = out.iter().map(u32::to_string).collect();
    println!("out {}", ids.join(" "));
    println!("class {:?}", kernels.class);
    println!(
        "prefill {} tokens {:.3}s ({:.1} tok/s); decode {} tokens {:.3}s ({:.2} tok/s)",
        prompt.len(),
        prefill.as_secs_f64(),
        prompt.len() as f64 / prefill.as_secs_f64(),
        n - 1,
        decode.as_secs_f64(),
        (n - 1) as f64 / decode.as_secs_f64()
    );
}
