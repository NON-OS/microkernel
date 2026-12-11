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
//! tide-spec MODEL DRAFT SESSIONS TOKENS K [THREADS]: SESSIONS sessions on
//! MODEL, streamed through the tide, with DRAFT kept in memory proposing K
//! tokens each per wave (K 0: no draft). Each session asks greedily for
//! TOKENS tokens; the program runs waves until all are made and prints the
//! waves taken, the tokens per wave, the proposals kept, and each session
//! output digest, which must not depend on K.

use std::path::Path;
use std::time::Instant;
use tide_abi::{token_digest, KvBits, Mode, Priority};
use tide_bench::{prompts, Loaded, Streamed as Open, Threads};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, SessionSpec, Streamed, Submission};
use tide_engine::forward::Ctx;
use tide_engine::kernels;
use tide_engine::model::Resident as Whole;
use tide_engine::tide::Tide;

fn fail(why: String) -> ! {
    eprintln!("tide-spec: {why}");
    std::process::exit(1)
}

fn arg(args: &[String], i: usize, default: usize) -> usize {
    args.get(i)
        .map_or(default, |a| a.parse().unwrap_or_else(|_| fail(format!("{a}: not a number"))))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!("usage: tide-spec MODEL DRAFT SESSIONS TOKENS K [THREADS]");
        std::process::exit(2);
    }
    let (n, want, k, threads) =
        (arg(&args, 3, 1), arg(&args, 4, 1), arg(&args, 5, 0), arg(&args, 6, 4));
    let pool = Threads::new(threads).unwrap_or_else(|e| fail(e));
    let kern = kernels::best();
    let (cfg, refs, plan, mut io) = Open::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
    let d = Loaded::open(Path::new(&args[2])).unwrap_or_else(|e| fail(e));
    let dstore = Whole { file: &d.file };
    let mut draft = Resident {
        cx: Ctx { pool: &pool, kernels: kern, store: &dstore, cfg: &d.cfg, refs: &d.refs },
    };
    let tide = Tide { pool: &pool, kernels: kern, cfg: &cfg, refs: &refs, plan: &plan };
    let mut target = Streamed { tide, io: &mut io };
    let mut e =
        Engine::new(cfg, ModelId { sha256: [0; 32], cpu_class: kern.class, engine_version: 1 });
    if k > 0 {
        e.attach_draft(d.cfg, [0; 32], d.cfg.n_vocab == cfg.n_vocab)
            .unwrap_or_else(|e| fail(format!("draft: {e}")));
    }
    let (_, tokens, last) = prompts::prefill(n);
    let mut sessions = Vec::new();
    let mut start = 0;
    for end in last {
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: 0,
            kv_bits: KvBits::F16,
            prefix: [0; 32],
            draft_k: k as u32,
        };
        let s = e.open_session(spec).unwrap_or_else(|e| fail(format!("session: {e}")));
        let ask = Submission {
            input: &tokens[start..=end],
            stop: &[],
            max_new: want as u32,
            temperature_16: 0,
            top_k: 0,
            top_p_16: 1 << 16,
        };
        e.submit(s, ask).unwrap_or_else(|e| fail(format!("submit: {e}")));
        sessions.push(s);
        start = end + 1;
    }
    let t0 = Instant::now();
    let first = e.step(&mut target, None, n).unwrap_or_else(|e| fail(format!("{e:?}")));
    println!("prefill wave: {first} tokens, {:.1}s", t0.elapsed().as_secs_f64());
    let (t1, mut made, mut waves) = (Instant::now(), 0, 0);
    loop {
        let tw = Instant::now();
        let d: Option<&mut dyn Runner> = if k > 0 { Some(&mut draft) } else { None };
        let got = e.step(&mut target, d, n).unwrap_or_else(|e| fail(format!("{e:?}")));
        if got == 0 {
            break;
        }
        made += got;
        waves += 1;
        println!("wave {waves}: {got} tokens, {:.1}s", tw.elapsed().as_secs_f64());
    }
    let secs = t1.elapsed().as_secs_f64();
    let st = e.status(target.bytes_streamed());
    println!(
        "K={k}: {made} tokens in {waves} waves, {:.2} per session per wave, {:.2} tok/s, {} proposals kept",
        made as f64 / (waves * n) as f64,
        made as f64 / secs,
        st.drafted_accepted
    );
    for s in sessions {
        let (out, ..) = e.poll(s, usize::MAX).unwrap_or_else(|e| fail(format!("poll: {e}")));
        let digest = token_digest(out.iter().copied());
        println!(
            "session {s}: {} tokens, first {:?}, digest {:02x}{:02x}{:02x}{:02x}",
            out.len(),
            &out[..out.len().min(8)],
            digest[0],
            digest[1],
            digest[2],
            digest[3]
        );
    }
}
