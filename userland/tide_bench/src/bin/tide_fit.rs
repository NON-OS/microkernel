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
//! tide-fit MODEL BUDGET_MIB [SESSIONS [TOKENS]]: a fitted mixture of
//! experts. SESSIONS sessions ask TOKENS greedy tokens each through the
//! tide while a profile counts the experts they choose; the most chosen are
//! kept in memory up to BUDGET_MIB; then SESSIONS other sessions, with other
//! prompts, run with the full model and with the fitted one. Prints the
//! bytes read per wave and the tokens/s of each, and the outputs' digest,
//! which the two share exactly. The fitted model is written to the working
//! directory as `tide-fitted-<digest>`, the file engine.tide serves it from.

use core::cell::RefCell;
use std::path::Path;
use tide_bench::{workload, Streamed as Open, Threads};
use tide_engine::engine::Streamed;
use tide_engine::model::Ffn;
use tide_engine::tide::{ExpertCache, Hooks, Profile, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-fit: {why}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: tide-fit MODEL BUDGET_MIB [SESSIONS [TOKENS]]");
        std::process::exit(2);
    }
    let num = |i: usize, d: u64| {
        args.get(i).map_or(d, |a| a.parse().unwrap_or_else(|_| fail(format!("{a}: not a number"))))
    };
    let (budget, n, want) = (num(2, 1024) << 20, num(3, 8) as usize, num(4, 16) as u32);
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let (cfg, refs, plan, mut io) = Open::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
    let x = cfg.experts.unwrap_or_else(|| fail("not a mixture of experts".into()));
    let tide = |hooks| Tide {
        pool: &pool,
        kernels: tide_bench::best(),
        cfg: &cfg,
        refs: &refs,
        plan: &plan,
        hooks,
    };

    let profile = RefCell::new(Profile::new(cfg.n_layer, x.count));
    let run = workload(
        Streamed { tide: tide(Hooks { profile: Some(&profile), ..Hooks::default() }), io: &mut io },
        cfg,
        n,
        0,
        want,
    );
    println!("profiled {n} sessions: {:.1} GB read in {:.1}s", run.read as f64 / 1e9, run.secs);
    let Ffn::Moe { gate, up, down, .. } = &refs.layers[0].ffn else {
        fail("no experts in layer 0".into())
    };
    let expert = (gate.bytes + up.bytes + down.bytes) / x.count as u64;
    let fitted = profile.borrow().fit(budget, expert);
    let file = tide_bench::fitted::write(Path::new(&args[1]), &fitted, x.count, Path::new("."))
        .unwrap_or_else(|e| fail(e));
    println!("fitted model written to {}: lay it on the disk plan with --import", file.display());
    let cache =
        ExpertCache::load(&fitted, &cfg, &refs, &mut io).unwrap_or_else(|e| fail(format!("{e:?}")));
    println!(
        "fitted: {} of {} experts kept, {:.0} MiB in memory",
        fitted.experts(),
        x.count * cfg.n_layer,
        cache.bytes() as f64 / 1048576.0
    );

    for (name, hooks) in [
        ("full", Hooks::default()),
        ("fitted", Hooks { experts: Some(&cache), ..Hooks::default() }),
    ] {
        let run = workload(Streamed { tide: tide(hooks), io: &mut io }, cfg, n, n, want);
        let (waves, read, secs, digest) = (run.waves, run.read, run.secs, run.digest());
        println!(
            "{name}: {waves} waves, {:.0} MiB read a wave, {:.2} tok/s, outputs {:02x}{:02x}{:02x}{:02x}",
            read as f64 / waves as f64 / 1048576.0,
            (n as u32 * want) as f64 / secs,
            digest[0], digest[1], digest[2], digest[3]
        );
    }
}
