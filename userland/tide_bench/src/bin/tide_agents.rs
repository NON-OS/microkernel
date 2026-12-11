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
//! tide-agents MODEL ALIVE ACTIVE VAULT: ALIVE agents on one model, ACTIVE
//! at a time. Every agent opens on a shared prefix (the bench prompt) at the
//! 4-bit width and asks its own question for 8 tokens; the engine runs
//! ACTIVE of them per wave and, between waves, puts the idle ones to sleep
//! in the directory VAULT until the caches in memory fit ACTIVE agents.
//! Then 32 agents are woken and each asks 8 more tokens. Prints the agents
//! alive, asleep and riding, the bytes in memory and in the vault, the time
//! a sleep and a wake take, and the peak resident memory.

use std::path::{Path, PathBuf};
use std::time::Instant;
use tide_abi::KvBits;
use tide_bench::vault::Directory;
use tide_bench::{asks, peak_rss_kib, prompts, Loaded, Threads};
use tide_engine::engine::{Engine, ModelId, Resident};
use tide_engine::forward::Ctx;
use tide_engine::kernels;
use tide_engine::model::Resident as Whole;

fn fail(why: String) -> ! {
    eprintln!("tide-agents: {why}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("usage: tide-agents MODEL ALIVE ACTIVE VAULT");
        std::process::exit(2);
    }
    let num =
        |a: &String| a.parse::<usize>().unwrap_or_else(|_| fail(format!("{a}: not a number")));
    let (alive, active) = (num(&args[2]), num(&args[3]).max(1));
    let m = Loaded::open(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
    let mut vault = Directory::new(PathBuf::from(&args[4])).unwrap_or_else(|e| fail(e.to_string()));
    let pool = Threads::new(4).unwrap_or_else(|e| fail(e));
    let store = Whole { file: &m.file };
    let mut run = Resident {
        cx: Ctx {
            pool: &pool,
            kernels: kernels::best(),
            store: &store,
            cfg: &m.cfg,
            refs: &m.refs,
        },
    };
    let mut e = Engine::new(
        m.cfg,
        ModelId { sha256: [0; 32], cpu_class: kernels::best().class, engine_version: 1 },
    );
    let (prefix, _) = e
        .put_prefix(&mut run, &prompts::PROMPT, KvBits::Q4)
        .unwrap_or_else(|e| fail(format!("prefix {e}")));

    let ids: Vec<u64> = (0..alive)
        .map(|_| {
            e.open_session(asks::session(KvBits::Q4, prefix, 0))
                .unwrap_or_else(|e| fail(format!("{e}")))
        })
        .collect();
    let question =
        |i: usize| [151645, 198, 151644, 872, 198, prompts::WORDS[i % 8] + (i / 8) as u32];
    let (t0, mut sleeps, mut slept_secs, mut most) = (Instant::now(), 0, 0f64, 0u64);
    for (i, s) in ids.iter().enumerate() {
        e.submit(*s, asks::greedy(&question(i), 8)).unwrap_or_else(|e| fail(format!("{e}")));
        if (i + 1) % active == 0 || i + 1 == alive {
            // Agents opened earlier and idle until now may be asleep.
            e.wake_busy(&mut vault).unwrap_or_else(|e| fail(format!("wake {e}")));
            while e.step(&mut run, None, active).unwrap_or_else(|e| fail(format!("{e:?}"))) > 0 {}
            most = most.max(e.status(0).kv_bytes);
            // Memory for the agents of one wave: the rest go to the vault.
            let st = e.status(0);
            let budget = st.kv_bytes / (st.sessions_alive - st.sessions_asleep).max(1) as u64
                * active as u64;
            let ts = Instant::now();
            sleeps +=
                e.make_room(budget, &mut vault).unwrap_or_else(|e| fail(format!("sleep {e}")));
            slept_secs += ts.elapsed().as_secs_f64();
        }
    }
    let st = e.status(0);
    println!(
        "{alive} agents made {} tokens in {:.1}s; {} asleep, KV in memory {:.1} MiB (most {:.1}), in the vault {:.1} MiB",
        st.tokens,
        t0.elapsed().as_secs_f64(),
        st.sessions_asleep,
        st.kv_bytes as f64 / 1048576.0,
        most as f64 / 1048576.0,
        vault.held as f64 / 1048576.0
    );
    println!("a sleep took {:.2} ms on average", 1e3 * slept_secs / sleeps.max(1) as f64);
    let woken: Vec<u64> = ids.iter().step_by((alive / 32).max(1)).take(32).copied().collect();
    for s in &woken {
        e.submit(*s, asks::greedy(&[11, 12], 8)).unwrap_or_else(|e| fail(format!("{e}")));
    }
    let tw = Instant::now();
    let n = e.wake_busy(&mut vault).unwrap_or_else(|e| fail(format!("wake {e}")));
    let wake = tw.elapsed().as_secs_f64();
    let riding = e.status(0).sessions_active;
    while e.step(&mut run, None, 32).unwrap_or_else(|e| fail(format!("{e:?}"))) > 0 {}
    println!(
        "woke {n} agents in {:.1} ms ({:.2} ms each); {riding} riding a wave together",
        wake * 1e3,
        wake * 1e3 / n.max(1) as f64
    );
    println!(
        "alive {}, asleep {}, peak RSS {:.0} MiB",
        e.status(0).sessions_alive,
        e.status(0).sessions_asleep,
        peak_rss_kib() as f64 / 1024.0
    );
}
