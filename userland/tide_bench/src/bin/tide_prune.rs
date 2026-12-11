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
//! tide-prune MODEL K OUT [SESSIONS [TOKENS]]: a smaller mixture of
//! experts, accepted only through sealed tests. SESSIONS sessions ask
//! TOKENS greedy tokens each while a profile counts the experts they
//! choose (chat requests in the template of the model and tokens); OUT is
//! written with the K of each layer most chosen experts alone.
//! Then the sealed set, SESSIONS other sessions with other prompts and the
//! full model tokens as what each must give, runs on OUT: the pruned
//! model is accepted only if every test gives the tokens of the full model.

use core::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::os::unix::fs::FileExt;
use std::path::Path;
use tide_bench::{header, prompts, run_prompts, Run, Streamed as Open, Threads};
use tide_engine::engine::Streamed;
use tide_engine::gguf::Piece;
use tide_engine::tide::{Hooks, Profile, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-prune: {why}");
    std::process::exit(1)
}

/// Writes `pieces` after `header`, copying from `src`.
fn write(out: &Path, header: &[u8], pieces: &[Piece], src: &File) -> std::io::Result<()> {
    let mut w = BufWriter::with_capacity(8 << 20, File::create(out)?);
    w.write_all(header)?;
    let mut buf = vec![0u8; 8 << 20];
    for p in pieces {
        match p {
            Piece::Zeros(n) => w.write_all(&vec![0u8; *n as usize])?,
            Piece::Copy { from, len } => {
                let mut at = 0u64;
                while at < *len {
                    let n = (len - at).min(buf.len() as u64) as usize;
                    src.read_exact_at(&mut buf[..n], from + at)?;
                    w.write_all(&buf[..n])?;
                    at += n as u64;
                }
            }
        }
    }
    w.flush()
}

fn sealed(path: &Path, pool: &Threads, tests: &[Vec<u32>], want: u32) -> Run {
    let (cfg, refs, plan, mut io) = Open::open(path).unwrap_or_else(|e| fail(e));
    let kernels = tide_bench::best();
    let tide = Tide { pool, kernels, cfg: &cfg, refs: &refs, plan: &plan, hooks: Hooks::default() };
    run_prompts(Streamed { tide, io: &mut io }, cfg, tests, want)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: tide-prune MODEL K OUT [SESSIONS [TOKENS]]");
        std::process::exit(2);
    }
    let num = |i: usize, d: u64| {
        args.get(i).map_or(d, |a| a.parse().unwrap_or_else(|_| fail(format!("{a}: not a number"))))
    };
    let (k, n, want) = (num(2, 0) as usize, num(4, 8) as usize, num(5, 16) as u32);
    let (model, out) = (Path::new(&args[1]), Path::new(&args[3]));
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let (cfg, refs, plan, mut io) = Open::open(model).unwrap_or_else(|e| fail(e));
    let x = cfg.experts.unwrap_or_else(|| fail("not a mixture of experts".into()));
    if k < x.used || k > x.count {
        fail(format!("K must lie between {} used and {} experts", x.used, x.count));
    }
    let g = header(model).unwrap_or_else(|e| fail(e));
    let asked = |first| prompts::chat(&g, first, n).unwrap_or_else(|e| fail(e));
    let (profiled, tests) = (asked(0), asked(n));
    let profile = RefCell::new(Profile::new(cfg.n_layer, x.count));
    let hooks = Hooks { profile: Some(&profile), ..Hooks::default() };
    let tide = Tide {
        pool: &pool,
        kernels: tide_bench::best(),
        cfg: &cfg,
        refs: &refs,
        plan: &plan,
        hooks,
    };
    let run = run_prompts(Streamed { tide, io: &mut io }, cfg, &profiled, want);
    println!("profiled {n} sessions of {want} tokens in {:.0} s", run.secs);
    let key = g.arch_key(b"expert_count").unwrap_or_else(|e| fail(format!("{e:?}")));
    let rw = g
        .without_experts(&key, x.count, &profile.borrow().top(k).keep)
        .unwrap_or_else(|e| fail(format!("{e:?}")));
    let src = File::open(model).unwrap_or_else(|e| fail(format!("{}: {e}", model.display())));
    write(out, &rw.header, &rw.pieces, &src)
        .unwrap_or_else(|e| fail(format!("{}: {e}", out.display())));
    let full_bytes = src
        .metadata()
        .map(|m| m.len())
        .unwrap_or_else(|e| fail(format!("{}: {e}", model.display())));
    println!(
        "wrote {}: {} of {} experts a layer, {:.2} GB against {:.2} GB",
        out.display(),
        k,
        x.count,
        rw.len() as f64 / 1e9,
        full_bytes as f64 / 1e9
    );
    let (full, small) = (sealed(model, &pool, &tests, want), sealed(out, &pool, &tests, want));
    let mut passed = 0;
    for (i, (f, s)) in full.outputs.iter().zip(&small.outputs).enumerate() {
        let agree = f.iter().zip(s).take_while(|(a, b)| a == b).count();
        passed += usize::from(f == s);
        println!(
            "sealed test {i}: {}",
            if f == s { "passed".to_string() } else { format!("failed at token {agree}") }
        );
    }
    for (name, r) in [("full", &full), ("pruned", &small)] {
        println!(
            "{name}: {:.0} MiB read a wave, {:.2} tok/s",
            r.read as f64 / r.waves as f64 / 1048576.0,
            (n as u32 * want) as f64 / r.secs
        );
    }
    match passed == n {
        true => println!("accepted: every sealed test gives the full model's tokens"),
        false => println!("refused: {} of {n} sealed tests differ", n - passed),
    }
}
