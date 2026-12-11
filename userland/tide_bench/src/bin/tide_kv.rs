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
//! tide-kv MODEL [SESSIONS [TOKENS]]: what a cache width costs and changes.
//! A 256-token project prefix is made by the model itself (the bench prompt
//! and its own greedy reply), then for f16, 8 and 4 bits SESSIONS sessions
//! open on that prefix, each asks its own question for TOKENS greedy
//! tokens, and the program prints the bytes the prefix and each session
//! hold, how often the top of each width token at a position is f16 when
//! both read the tokens of the f16 run, and how many leading tokens each width
//! own run shares with those of f16.

use std::path::Path;
use tide_abi::KvBits;
use tide_bench::{asks, forced, prompts, Loaded, Threads};
use tide_engine::engine::{Engine, ModelId, Resident};
use tide_engine::forward::Ctx;
use tide_engine::model::Resident as Whole;

fn fail(why: String) -> ! {
    eprintln!("tide-kv: {why}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let m = Loaded::open(Path::new(
        args.get(1).unwrap_or_else(|| fail("usage: tide-kv MODEL [SESSIONS [TOKENS]]".into())),
    ))
    .unwrap_or_else(|e| fail(e));
    let n: usize =
        args.get(2).map_or(8, |a| a.parse().unwrap_or_else(|_| fail(format!("{a}: not a number"))));
    let want: u32 = args
        .get(3)
        .map_or(32, |a| a.parse().unwrap_or_else(|_| fail(format!("{a}: not a number"))));
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let store = Whole { file: &m.file };
    let mut run = Resident::new(Ctx {
        pool: &pool,
        kernels: tide_bench::best(),
        store: &store,
        cfg: &m.cfg,
        refs: &m.refs,
    });
    let id = ModelId { sha256: [0; 32], cpu_class: tide_bench::best().class, engine_version: 1 };

    let mut e = Engine::new(m.cfg, id);
    let s = e
        .open_session(asks::session(KvBits::F16, [0; 32], 0))
        .unwrap_or_else(|e| fail(format!("{e}")));
    e.submit(s, asks::greedy(&prompts::PROMPT, 256 - prompts::PROMPT.len() as u32))
        .unwrap_or_else(|e| fail(format!("{e}")));
    while e.step(&mut run, None, 1).unwrap_or_else(|e| fail(format!("{e:?}"))) > 0 {}
    let prefix: Vec<u32> = prompts::PROMPT
        .iter()
        .copied()
        .chain(e.poll(s, usize::MAX).map(|p| p.0).unwrap_or_else(|e| fail(format!("poll {e}"))))
        .collect();

    // The question of each session: an end of turn, a user turn, and one word.
    let questions: Vec<[u32; 6]> = (0..n)
        .map(|i| [151645, 198, 151644, 872, 198, prompts::WORDS[i % 8] + (i / 8) as u32])
        .collect();
    let per_position = |bits| {
        let (heads, key, value) = m.cfg.cache();
        let f = tide_engine::kv::KvFormat::split(bits, (heads * key, key), (heads * value, value));
        m.cfg.n_layer * f.map_or(0, |f| f.keys().row_bytes() + f.row_bytes())
    };
    let mut reference: Vec<Vec<u32>> = Vec::new();
    println!("prefix {} tokens; {n} sessions, {want} tokens each", prefix.len());
    println!("bits  bytes/position  prefix KiB  per session KiB  top-1 as f16  same leading tokens as f16");
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        let mut e = Engine::new(m.cfg, id);
        let (pid, pbytes) =
            e.put_prefix(&mut run, &prefix, bits).unwrap_or_else(|e| fail(format!("prefix {e}")));
        let ss: Vec<u64> = questions
            .iter()
            .map(|q| {
                let s = e
                    .open_session(asks::session(bits, pid, 0))
                    .unwrap_or_else(|e| fail(format!("{e}")));
                e.submit(s, asks::greedy(q, want)).unwrap_or_else(|e| fail(format!("{e}")));
                s
            })
            .collect();
        while e.step(&mut run, None, n).unwrap_or_else(|e| fail(format!("{e:?}"))) > 0 {}
        let outs: Vec<Vec<u32>> = ss
            .iter()
            .map(|s| {
                e.poll(*s, usize::MAX).map(|p| p.0).unwrap_or_else(|e| fail(format!("poll {e}")))
            })
            .collect();
        if reference.is_empty() {
            reference = outs.clone();
        }
        let same: Vec<usize> = outs
            .iter()
            .zip(&reference)
            .map(|(a, b)| a.iter().zip(b).take_while(|(x, y)| x == y).count())
            .collect();
        let own = (e.status(0).kv_bytes - pbytes) as f64 / n as f64 / 1024.0;
        let top1 = forced::agreement(run.cx, &prefix, &questions, &reference, bits);
        println!(
            "{:<5} {:>14}  {:>10.0}  {:>15.0}  {:>11.1}%  {:?}",
            bits as u32,
            per_position(bits),
            pbytes as f64 / 1024.0,
            own,
            100.0 * top1,
            same
        );
    }
}
