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

//! Proving many slots at once. Each proof is independent, so up to
//! `budget::workers` run together, each slot is first looked up in the proof
//! cache, and the trailers come back in slot order whatever order they finish
//! in. One line per proof and one for the run go to stderr.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use nonos_attest_path::Kind;

use super::check::check_v4;
use super::prove::prove_v4;
use super::{budget, cache};

/// One slot to prove: its kind, its context and its v3 path.
pub struct Job {
    pub kind: Kind,
    pub ctx: Vec<u8>,
    pub path: Vec<u8>,
}

type Slot = Option<Result<Vec<u8>, String>>;

pub fn prove_all(root: &[u8; 32], jobs: &[Job]) -> Result<Vec<Vec<u8>>, String> {
    let next = AtomicUsize::new(0);
    let hits = AtomicUsize::new(0);
    let out: Mutex<Vec<Slot>> = Mutex::new(vec![None; jobs.len()]);
    let start = Instant::now();
    let n = budget::workers(jobs.len());
    eprintln!(
        "proofs: {} slots, {n} at a time, budget {} MiB",
        jobs.len(),
        budget::memory_budget() >> 20
    );
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(j) = jobs.get(i) else { break };
                let t = Instant::now();
                let (r, hit) = one(root, j);
                hits.fetch_add(hit as usize, Ordering::Relaxed);
                line(i, j.kind, t.elapsed().as_millis(), hit);
                if let Ok(mut o) = out.lock() {
                    o[i] = Some(r.map_err(|e| format!("slot {i}: {e}")));
                }
            });
        }
    });
    let hits = hits.into_inner();
    eprintln!(
        "proofs: {} total, {hits} from the cache, {} proved, {n} workers, {:.1} s wall, peak RSS {} KiB",
        jobs.len(),
        jobs.len() - hits,
        start.elapsed().as_secs_f64(),
        budget::peak_rss_kb().map_or("unknown".into(), |k| k.to_string())
    );
    let done = out.into_inner().map_err(|_| "a prover thread panicked")?;
    let never = |i| Err(format!("slot {i} was never proven"));
    done.into_iter().enumerate().map(|(i, r)| r.unwrap_or_else(|| never(i))).collect()
}

/// The trailer for one job and whether the cache held it. A cached trailer
/// that the verifier refuses is proved again and replaced.
fn one(root: &[u8; 32], j: &Job) -> (Result<Vec<u8>, String>, bool) {
    let at = cache::entry(root, j.kind, &j.ctx, &j.path);
    if let Some(t) = at.as_ref().and_then(cache::load) {
        if check_v4(root, j.kind, &j.ctx, &t).is_ok() {
            return (Ok(t), true);
        }
    }
    let r = prove_v4(root, j.kind, &j.ctx, &j.path);
    if let (Ok(t), Some(at)) = (&r, &at) {
        cache::store(at, t);
    }
    (r, false)
}

/// Per proof: slot, kind, format, milliseconds, the peak RSS of the process so
/// far (proofs run side by side, so the peak of no one proof is separable),
/// and whether the cache held it.
fn line(slot: usize, kind: Kind, ms: u128, hit: bool) {
    let rss = budget::peak_rss_kb().map_or("unknown".into(), |k| k.to_string());
    let from = if hit { "cache" } else { "proved" };
    eprintln!("proof: slot {slot} kind {kind:?} format 8 {ms} ms peak {rss} KiB {from}");
}
