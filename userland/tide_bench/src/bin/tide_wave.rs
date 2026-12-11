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
//! tide-wave MODEL SESSIONS STEPS [THREADS]: runs SESSIONS sessions through
//! a streamed model, one prefill wave and then STEPS decode waves, every
//! unit read from the drive with O_DIRECT once per wave. Each session
//! prompt is a chat prompt with one word changed so no two are alike.
//! Prints per wave its time, tokens and bytes read, then the totals and
//! the peak resident memory of the process.

use std::path::Path;
use std::time::Instant;
use tide_bench::{peak_rss_kib, prompts, Streamed, Threads};
use tide_engine::forward::Row;
use tide_engine::kernels;
use tide_engine::kv::KvCache;
use tide_engine::sample::{sample, Sampling};
use tide_engine::tide::{wave, Hooks, Prefetch, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-wave: {why}");
    std::process::exit(1)
}

fn arg(args: &[String], i: usize, default: usize) -> usize {
    args.get(i)
        .map_or(default, |a| a.parse().unwrap_or_else(|_| fail(format!("{a}: not a number"))))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: tide-wave MODEL SESSIONS STEPS [THREADS]");
        std::process::exit(2);
    }
    let path = Path::new(&args[1]);
    let (n, steps, threads) = (arg(&args, 2, 1), arg(&args, 3, 1), arg(&args, 4, 4));
    let (cfg, refs, plan, mut io) = Streamed::open(path).unwrap_or_else(|e| fail(e));
    let pool = Threads::new(threads).unwrap_or_else(|e| fail(e));
    let t = Tide {
        pool: &pool,
        kernels: kernels::best(),
        cfg: &cfg,
        refs: &refs,
        plan: &plan,
        hooks: Hooks::default(),
    };
    println!(
        "model {} layers, {} units, largest {:.1} MiB, class {:?}",
        cfg.n_layer,
        plan.units.len(),
        plan.max_unit as f64 / 1048576.0,
        t.kernels.class
    );

    let mut kvs: Vec<KvCache> = (0..n).map(|_| KvCache::f16(&cfg)).collect();
    let (mut rows, mut tokens, mut last) = prompts::prefill(n);
    let mut out: Vec<Vec<u32>> = vec![Vec::new(); n];
    let (mut generated, t0, read0) = (0usize, Instant::now(), io.bytes_read());
    let mut decode_secs = 0f64;
    for w in 0..=steps {
        let (tw, before) = (Instant::now(), io.bytes_read());
        let logits = wave(&t, &mut io, &rows, &tokens, &mut kvs, &last)
            .unwrap_or_else(|e| fail(format!("wave: {e:?}")));
        let mut next_rows = Vec::new();
        let mut next_tokens = Vec::new();
        for (s, l) in logits.chunks_exact(cfg.n_vocab).enumerate() {
            let pos = rows[last[s]].pos + 1;
            let tok = sample(l, &Sampling::GREEDY, pos as u64);
            out[s].push(tok);
            next_rows.push(Row { slot: s, pos });
            next_tokens.push(tok);
        }
        generated += n;
        let secs = tw.elapsed().as_secs_f64();
        if w > 0 {
            decode_secs += secs;
        }
        let mib = (io.bytes_read() - before) as f64 / 1048576.0;
        println!(
            "wave {w}: {} rows, {n} tokens, {secs:.2}s, {mib:.0} MiB read, {:.2} GB/s",
            rows.len(),
            mib / 1024.0 / secs
        );
        last = (0..n).collect();
        rows = next_rows;
        tokens = next_tokens;
    }
    let secs = t0.elapsed().as_secs_f64();
    let kv: usize = kvs.iter().map(|k| k.bytes()).sum();
    println!("session 0: {:?}", out[0]);
    if steps > 0 {
        let per_wave = decode_secs / steps as f64;
        println!(
            "decode waves: {per_wave:.2}s each, {n} tokens per wave, {:.2} tok/s",
            n as f64 / per_wave
        );
    }
    println!(
        "{generated} tokens in {secs:.1}s: {:.2} tok/s aggregate, {:.2} GB read, KV {:.1} MiB, peak RSS {:.0} MiB",
        generated as f64 / secs,
        (io.bytes_read() - read0) as f64 / 1e9,
        kv as f64 / 1048576.0,
        peak_rss_kib() as f64 / 1024.0
    );
}
