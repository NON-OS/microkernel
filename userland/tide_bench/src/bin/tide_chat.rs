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
//! tide-chat AGENTS_MODEL CHAT_MODEL AGENTS TOKENS SHARE [streamed]: one
//! chat on CHAT_MODEL, resident and interactive, asks 32 greedy tokens while
//! AGENTS agents on AGENTS_MODEL (resident, or riding the tide with
//! "streamed") each ask TOKENS. After each layer or unit of the agents'
//! waves the lane of the chat runs tokens until it has used SHARE of the time
//! since the last time it ran (0 for one token each time). Prints the
//! chat first-token time and its time per token alone and beside the
//! agents, and the agents' tokens/s with and without the chat.

use std::cell::RefCell;
use std::path::Path;
use std::time::Instant;
use tide_abi::{KvBits, Priority};
use tide_bench::{asks, prompts, Loaded, Streamed as Open, Threads};
use tide_engine::engine::{Engine, ModelId, Resident, Runner, Streamed};
use tide_engine::forward::Ctx;
use tide_engine::kernels;
use tide_engine::model::Resident as Whole;
use tide_engine::tide::{Hooks, Tide};

fn fail(why: String) -> ! {
    eprintln!("tide-chat: {why}");
    std::process::exit(1)
}

/// The agents' run: their tokens/s, with `between` after each layer or unit.
fn agents(runner: &mut dyn Runner, e: &mut Engine, n: usize, want: u32) -> f64 {
    let (_, tokens, last) = prompts::prefill(n);
    let mut start = 0;
    for end in last {
        let s = e
            .open_session(asks::session(KvBits::Q8, [0; 32], 0))
            .unwrap_or_else(|e| fail(format!("{e}")));
        e.submit(s, asks::greedy(&tokens[start..=end], want))
            .unwrap_or_else(|e| fail(format!("{e}")));
        start = end + 1;
    }
    // A wave carries at most 64 rows, so the prompts take several waves
    // and no layer runs long while the chat waits.
    e.set_rows_per_wave(64);
    let (t, mut made) = (Instant::now(), 0);
    while e.status(0).sessions_active > 0 {
        made += e.step(runner, None, n).unwrap_or_else(|err| fail(format!("{err:?}")));
    }
    made as f64 / t.elapsed().as_secs_f64()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!("usage: tide-chat AGENTS_MODEL CHAT_MODEL AGENTS TOKENS SHARE [streamed]");
        std::process::exit(2);
    }
    let (n, want): (usize, u32) = (args[3].parse().unwrap_or(32), args[4].parse().unwrap_or(16));
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let k = kernels::best();
    let id = ModelId { sha256: [0; 32], cpu_class: k.class, engine_version: 1 };
    let chat_model = Loaded::open(Path::new(&args[2])).unwrap_or_else(|e| fail(e));
    let chat_store = Whole { file: &chat_model.file };
    let chat_cx = Ctx {
        pool: &pool,
        kernels: k,
        store: &chat_store,
        cfg: &chat_model.cfg,
        refs: &chat_model.refs,
    };
    let chat = RefCell::new(Engine::new(chat_model.cfg, id));
    let open_chat = || {
        let mut c = chat.borrow_mut();
        let spec = tide_engine::engine::SessionSpec {
            priority: Priority::Interactive,
            ..asks::session(KvBits::Q8, [0; 32], 0)
        };
        let s = c.open_session(spec).unwrap_or_else(|e| fail(format!("{e}")));
        c.submit(s, asks::greedy(&prompts::PROMPT, 32)).unwrap_or_else(|e| fail(format!("{e}")));
    };
    let share: f64 = args[5].parse().unwrap_or_else(|_| fail(format!("{}: not a share", args[5])));
    let stamps = RefCell::new(Vec::new());
    let last = RefCell::new(Instant::now());
    let lane = || {
        let (begun, since) = (Instant::now(), last.borrow().elapsed().as_secs_f64());
        loop {
            let made = chat
                .borrow_mut()
                .step_interactive(&mut Resident::new(chat_cx), None)
                .unwrap_or_else(|e| fail(format!("{e:?}")));
            stamps.borrow_mut().extend((0..made).map(|_| Instant::now()));
            if made == 0 || begun.elapsed().as_secs_f64() >= share * since {
                break;
            }
        }
        *last.borrow_mut() = Instant::now();
    };
    let report = |what: &str, t0: Instant| {
        let s = stamps.borrow();
        let per = s.windows(2).map(|w| (w[1] - w[0]).as_secs_f64()).sum::<f64>()
            / (s.len().max(2) - 1) as f64;
        let first = s.first().map_or(0.0, |f| (*f - t0).as_secs_f64());
        println!(
            "chat {what}: {} tokens, first after {:.0} ms, then {:.0} ms each",
            s.len(),
            first * 1e3,
            per * 1e3
        );
    };

    // The chat alone, its lane run back to back.
    open_chat();
    let t0 = Instant::now();
    while chat.borrow().status(0).sessions_active > 0 {
        lane();
    }
    report("alone", t0);
    stamps.borrow_mut().clear();

    let streamed = args.get(6).map(String::as_str) == Some("streamed");
    let rate = |with_chat: bool| -> f64 {
        let between: Option<&dyn Fn()> = if with_chat { Some(&lane) } else { None };
        let mut e = if streamed {
            None
        } else {
            Some(Loaded::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e)))
        };
        match e.as_mut() {
            Some(m) => {
                let store = Whole { file: &m.file };
                let cx = Ctx { pool: &pool, kernels: k, store: &store, cfg: &m.cfg, refs: &m.refs };
                agents(&mut Resident { cx, between }, &mut Engine::new(m.cfg, id), n, want)
            }
            None => {
                let (cfg, refs, plan, mut io) =
                    Open::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
                let tide = Tide {
                    pool: &pool,
                    kernels: k,
                    cfg: &cfg,
                    refs: &refs,
                    plan: &plan,
                    hooks: Hooks { between, ..Hooks::default() },
                };
                agents(&mut Streamed { tide, io: &mut io }, &mut Engine::new(cfg, id), n, want)
            }
        }
    };
    println!("agents alone: {:.2} tok/s", rate(false));
    open_chat();
    let t0 = Instant::now();
    let with = rate(true);
    report(&format!("beside {n} agents"), t0);
    println!("agents beside the chat: {with:.2} tok/s");
}
