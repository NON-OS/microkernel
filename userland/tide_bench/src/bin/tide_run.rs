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
//! tide-run MODEL TOKENS N [THREADS [CLASS [streamed]]]: prefills the
//! comma-separated prompt token ids, decodes N tokens greedily on the CPU
//! class named (the best this CPU runs by default; "best" names it too),
//! the model in memory or, with "streamed", riding the tide, and prints
//! them with the time each phase took. "cache=<MiB>" after "streamed" keeps
//! routed experts across waves within that many MiB and prints its hits.

use std::cell::RefCell;
use std::path::Path;
use std::time::Instant;
use tide_bench::{class_named, Loaded, Streamed, Threads};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, Resident};
use tide_engine::sample::{sample, Sampling};
use tide_engine::tide::{wave, Hooks, Prefetch, Recent, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-run: {why}");
    std::process::exit(1)
}

fn number<T: std::str::FromStr>(what: &str, text: &str) -> T {
    text.trim().parse().unwrap_or_else(|_| fail(format!("{what}: not a number: {text}")))
}

/// The greedy tokens after `prompt`, `step(rows, tokens)` giving the last
/// row logits; and the prefill and the times of the decode.
fn generate(
    prompt: &[u32],
    n: usize,
    mut step: impl FnMut(&[Row], &[u32]) -> Vec<f32>,
) -> (Vec<u32>, f64, f64) {
    let t0 = Instant::now();
    let rows: Vec<Row> = (0..prompt.len()).map(|pos| Row { slot: 0, pos }).collect();
    let mut token = sample(&step(&rows, prompt), &Sampling::GREEDY, prompt.len() as u64);
    let prefill = t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let mut out = vec![token];
    for pos in prompt.len()..prompt.len() + n - 1 {
        token = sample(&step(&[Row { slot: 0, pos }], &[token]), &Sampling::GREEDY, pos as u64 + 1);
        out.push(token);
    }
    (out, prefill, t1.elapsed().as_secs_f64())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: tide-run MODEL TOKENS N [THREADS [CLASS [streamed [cache=MiB]]]]");
        std::process::exit(2);
    }
    let prompt: Vec<u32> = args[2].split(',').map(|t| number("token", t)).collect();
    let n: usize = number("count", &args[3]);
    let threads =
        Threads::new(args.get(4).map_or(4, |t| number("threads", t))).unwrap_or_else(|e| fail(e));
    if prompt.is_empty() || n == 0 {
        fail("an empty prompt or a count of 0".into());
    }
    let kernels = match args.get(5).map(String::as_str) {
        None | Some("best") => tide_bench::best(),
        Some(name) => class_named(name)
            .and_then(tide_bench::table)
            .unwrap_or_else(|| fail(format!("{name}: no such class on this CPU"))),
    };
    let path = Path::new(&args[1]);
    let last = |cfg: &Config, h: Vec<f32>| h[h.len() - cfg.n_embd..].to_vec();
    let (out, prefill, decode) = if args.get(6).map(String::as_str) == Some("streamed") {
        let (cfg, refs, plan, mut io) = Streamed::open(path).unwrap_or_else(|e| fail(e));
        let cache = args.get(7).and_then(|a| a.strip_prefix("cache="));
        let recent = cache.map(|m| RefCell::new(Recent::new(number::<u64>("cache", m) << 20)));
        let hooks = Hooks { recent: recent.as_ref(), ..Hooks::default() };
        let t = Tide { pool: &threads, kernels, cfg: &cfg, refs: &refs, plan: &plan, hooks };
        let mut kvs = [KvCache::f16(&cfg)];
        let done = generate(&prompt, n, |rows, tokens| {
            wave(&t, &mut io, rows, tokens, &mut kvs, &[rows.len() - 1])
                .unwrap_or_else(|e| fail(format!("{e:?}")))
        });
        if let Some(r) = recent.map(RefCell::into_inner) {
            let (held, read) = (r.held() >> 20, io.bytes_read() >> 20);
            println!(
                "experts kept {held} MiB: {} hits, {} misses; read {read} MiB",
                r.hits, r.misses
            );
        }
        done
    } else {
        let m = Loaded::open(path).unwrap_or_else(|e| fail(e));
        let store = Resident { file: &m.file };
        let cx = Ctx { pool: &threads, kernels, store: &store, cfg: &m.cfg, refs: &m.refs };
        let mut kvs = [KvCache::f16(&m.cfg)];
        generate(&prompt, n, |rows, tokens| {
            logits(cx, &last(&m.cfg, forward(cx, rows, tokens, &mut kvs)))
        })
    };
    let ids: Vec<String> = out.iter().map(u32::to_string).collect();
    println!("out {}", ids.join(" "));
    println!("class {:?}", kernels.class);
    println!(
        "prefill {} tokens {:.3}s ({:.1} tok/s); decode {} tokens {:.3}s ({:.2} tok/s)",
        prompt.len(),
        prefill,
        prompt.len() as f64 / prefill,
        n - 1,
        decode,
        (n - 1) as f64 / decode
    );
}
