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
//! them with the time each phase took. After "streamed", "held=<MiB>" holds
//! whole units in memory and "cache=<MiB>" keeps routed experts across
//! waves, each within that many MiB, "predict" reads the next layer
//! predicted experts ahead, "depth=<n>" keeps n reads in flight and
//! "reach=<n>" reads n units ahead; what was kept and read is printed.

use std::path::Path;
use std::time::Instant;
use tide_bench::{class_named, Keeping, Loaded, Streamed, Threads};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, Resident};
use tide_engine::sample::{sample, Sampling};
use tide_engine::tide::{wave, Prefetch, Tide};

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
        eprintln!(
            "usage: tide-run MODEL TOKENS N [THREADS [CLASS [streamed [held=MiB] [cache=MiB] [predict] [lfu=N] [depth=N] [reach=N]]]]"
        );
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
        let depth = args.iter().skip(7).find_map(|w| w.strip_prefix("depth="));
        let depth = depth.map_or(1, |d| number("depth", d));
        let (cfg, refs, plan, mut io) =
            Streamed::open_at_depth(path, depth).unwrap_or_else(|e| fail(e));
        let keep = Keeping::from_words(&args[7..], &plan, &mut io).unwrap_or_else(|e| fail(e));
        let hooks = keep.hooks();
        let t = Tide { pool: &threads, kernels, cfg: &cfg, refs: &refs, plan: &plan, hooks };
        let mut kvs = [KvCache::f16(&cfg)];
        let done = generate(&prompt, n, |rows, tokens| {
            keep.next_wave(n);
            wave(&t, &mut io, rows, tokens, &mut kvs, &[rows.len() - 1])
                .unwrap_or_else(|e| fail(format!("{e:?}")))
        });
        let (read, secs) = (io.bytes_read(), done.1 + done.2);
        println!("{}; {:.2} GB/s over the run", keep.said(&io), read as f64 / secs / 1e9);
        done
    } else {
        let m = Loaded::open(path).unwrap_or_else(|e| fail(e));
        let store = Resident { file: &m.file };
        let cx = Ctx { pool: &threads, kernels, store: &store, cfg: &m.cfg, refs: &m.refs };
        let mut kvs = [KvCache::f16(&m.cfg)];
        generate(&prompt, n, |rows, tokens| {
            logits(
                cx,
                &last(
                    &m.cfg,
                    forward(cx, rows, tokens, &mut kvs)
                        .unwrap_or_else(|e| fail(format!("forward: {e:?}"))),
                ),
            )
        })
    };
    let ids: Vec<String> = out.iter().map(u32::to_string).collect();
    println!("out {}", ids.join(" "));
    println!("class {:?} threads {}", kernels.class, threads.count());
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
