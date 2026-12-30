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
//! tide-oracle MODEL TOKENS N [ROUNDS]: the plan a booted Tide makes for a
//! decoding step, the preferred class of the CPU on every processor, timed
//! against an exhaustive search of every class this CPU runs at every
//! thread count. Each configuration decodes N tokens after the prompt, in
//! ROUNDS interleaved rounds (3 by default) so that drift of the host falls
//! on all of them alike; its median rate is kept. The last line is the
//! plan as a share of the best configuration.

use std::path::Path;
use std::time::Instant;
use tide_bench::{best, table, Loaded, Threads};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kernels::Kernels;
use tide_engine::kv::KvCache;
use tide_engine::sample::{sample, Sampling};
use tide_engine::CpuClass;

fn fail(why: String) -> ! {
    eprintln!("tide-oracle: {why}");
    std::process::exit(1)
}

fn number<T: std::str::FromStr>(what: &str, text: &str) -> T {
    text.trim().parse().unwrap_or_else(|_| fail(format!("{what}: not a number: {text}")))
}

/// Decode tokens a second after `prompt`, `n` tokens greedily.
fn rate(m: &Loaded, k: &'static Kernels, threads: usize, prompt: &[u32], n: usize) -> f64 {
    let pool = Threads::new(threads).unwrap_or_else(|e| fail(e));
    let store = tide_engine::model::Resident { file: &m.file };
    let cx = Ctx { pool: &pool, kernels: k, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut kvs = [KvCache::f16(&m.cfg)];
    let mut step = |rows: &[Row], tokens: &[u32]| {
        let h =
            forward(cx, rows, tokens, &mut kvs).unwrap_or_else(|e| fail(format!("forward: {e:?}")));
        logits(cx, &h[h.len() - m.cfg.n_embd..])
    };
    let rows: Vec<Row> = (0..prompt.len()).map(|pos| Row { slot: 0, pos }).collect();
    let mut token = sample(&step(&rows, prompt), &Sampling::GREEDY, prompt.len() as u64);
    let t = Instant::now();
    for pos in prompt.len()..prompt.len() + n {
        token = sample(&step(&[Row { slot: 0, pos }], &[token]), &Sampling::GREEDY, pos as u64 + 1);
    }
    n as f64 / t.elapsed().as_secs_f64()
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: tide-oracle MODEL TOKENS N [ROUNDS]");
        std::process::exit(2);
    }
    let prompt: Vec<u32> = args[2].split(',').map(|t| number("token", t)).collect();
    let n: usize = number("count", &args[3]);
    let rounds: usize = args.get(4).map_or(3, |r| number("rounds", r));
    if prompt.is_empty() || n == 0 || rounds == 0 {
        fail("an empty prompt, or a count or rounds of 0".into());
    }
    let cpus = std::thread::available_parallelism().map_or(1, |c| c.get());
    let m = Loaded::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
    let plan = (best().class, cpus);
    let classes: Vec<&'static Kernels> = CpuClass::ALL.iter().filter_map(|c| table(*c)).collect();
    let configs: Vec<(&'static Kernels, usize)> =
        classes.iter().flat_map(|k| (1..=cpus).map(move |t| (*k, t))).collect();
    let mut seen = vec![Vec::new(); configs.len()];
    for _ in 0..rounds {
        for (i, (k, t)) in configs.iter().enumerate() {
            seen[i].push(rate(&m, k, *t, &prompt, n));
        }
    }
    let rates: Vec<f64> = seen.into_iter().map(median).collect();
    for ((k, t), r) in configs.iter().zip(&rates) {
        println!("{:?} threads {t}: {r:.2} tok/s", k.class);
    }
    let at = |c: CpuClass, t: usize| configs.iter().position(|(k, n)| k.class == c && *n == t);
    let Some(p) = at(plan.0, plan.1) else {
        fail("the plan is not among the configurations".into())
    };
    let Some((b, top)) = rates.iter().copied().enumerate().max_by(|x, y| x.1.total_cmp(&y.1))
    else {
        fail("no configuration ran".into())
    };
    println!(
        "[TIDE-ORACLE] plan {:?} threads {}: {:.2} tok/s; best {:?} threads {}: {top:.2} tok/s; \
         plan at {:.1}% of the best of {} configurations",
        plan.0,
        plan.1,
        rates[p],
        configs[b].0.class,
        configs[b].1,
        100.0 * rates[p] / top,
        configs.len()
    );
}
