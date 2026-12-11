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
//! A workload the bench programs run on a streamed model: sessions with the
//! bench prompts asking greedily, waves until every one is done.

use crate::{asks, prompts};
use std::time::Instant;
use tide_abi::{token_digest, KvBits};
use tide_engine::engine::{Engine, ModelId, Streamed};

fn fail(why: String) -> ! {
    eprintln!("workload: {why}");
    std::process::exit(1)
}

/// Runs `n` sessions whose prompts start at word `first`, and returns the
/// waves, bytes read, seconds and the digest of every output in order.
pub fn workload(
    mut runner: Streamed,
    cfg: tide_engine::model::Config,
    n: usize,
    first: usize,
    want: u32,
) -> (u64, u64, f64, [u8; 32]) {
    let mut e = Engine::new(
        cfg,
        ModelId { sha256: [0; 32], cpu_class: runner.tide.kernels.class, engine_version: 1 },
    );
    let (_, tokens, last) = prompts::prefill(first + n);
    let mut sessions = Vec::new();
    let mut start = if first == 0 { 0 } else { last[first - 1] + 1 };
    for end in &last[first..] {
        let s = e
            .open_session(asks::session(KvBits::Q8, [0; 32], 0))
            .unwrap_or_else(|e| fail(format!("{e}")));
        e.submit(s, asks::greedy(&tokens[start..=*end], want))
            .unwrap_or_else(|e| fail(format!("{e}")));
        sessions.push(s);
        start = end + 1;
    }
    let (t, read0) = (Instant::now(), runner.io.bytes_read());
    while e.status(0).sessions_active > 0 {
        e.step(&mut runner, None, n).unwrap_or_else(|e| fail(format!("{e:?}")));
    }
    let outs: Vec<u32> = sessions
        .iter()
        .flat_map(|s| e.poll(*s, usize::MAX).map(|p| p.0).unwrap_or_default())
        .collect();
    (
        e.status(0).waves,
        runner.io.bytes_read() - read0,
        t.elapsed().as_secs_f64(),
        token_digest(outs),
    )
}
