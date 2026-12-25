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

//! What a cold Tor start costs net.anon on one core, measured on the host
//! over a live consensus and one live batch of microdescriptors: reading
//! the consensus, reading a batch (split, hashed, parsed), and holding
//! every relay's microdescriptor in the table the join searches, with the
//! time each takes and the most heap it holds. The network's part is not
//! in it. Fetch the two from an authority, gabelmoo here, and name them:
//!
//!   curl -s -o cons http://131.188.40.189/tor/status-vote/current/consensus-microdesc
//!   curl -s -o micro "http://131.188.40.189/tor/micro/d/<the first 92 m digests, - between>"
//!   ANON_LIVE_CONSENSUS=cons ANON_LIVE_MICRO=micro taskset -c 0 \
//!     cargo test --release --test tor_start -- --ignored --nocapture

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use anon_ntor_proofs::directory::consensus::parse;
use anon_ntor_proofs::directory::microdesc::{parse as micro, pieces, Microdesc};
use anon_ntor_proofs::manager::relays::take;
use anon_ntor_proofs::sha256::digest;

/* What net.anon asks of an authority at a time (manager/batch.rs). */
const PER_REQUEST: usize = 92;

struct Counted;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static TOP: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only the counts are kept.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            TOP.fetch_max(LIVE.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        // SAFETY: as System::dealloc, on what System gave.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

/// What `f` takes, its most heap above what was held before, and what it
/// leaves held.
fn cost<T>(f: impl FnOnce() -> T) -> (T, Duration, usize, usize) {
    let before = LIVE.load(Relaxed);
    TOP.store(before, Relaxed);
    let at = Instant::now();
    let out = f();
    let took = at.elapsed();
    (out, took, TOP.load(Relaxed) - before, LIVE.load(Relaxed) - before)
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn kib(n: usize) -> f64 {
    n as f64 / 1024.0
}

/// Every relay's microdescriptor taken into the table as net.anon took
/// them before: in consensus order, each put in place one by one.
fn held_one_by_one(digests: &[[u8; 32]], sample: &[Microdesc]) -> Vec<([u8; 32], Microdesc)> {
    let mut held: Vec<([u8; 32], Microdesc)> = Vec::new();
    for (i, d) in digests.iter().enumerate() {
        if let Err(at) = held.binary_search_by(|(h, _)| h.cmp(d)) {
            held.insert(at, (*d, sample[i % sample.len()].clone()));
        }
    }
    held
}

/// The same, as net.anon takes them now: each batch of 92 at once.
fn held_by_batch(digests: &[[u8; 32]], sample: &[Microdesc]) -> Vec<([u8; 32], Microdesc)> {
    let mut held: Vec<([u8; 32], Microdesc)> = Vec::new();
    for (b, batch) in digests.chunks(PER_REQUEST).enumerate() {
        let got = batch.iter().enumerate();
        let got = got.map(|(i, d)| (*d, sample[(b * PER_REQUEST + i) % sample.len()].clone()));
        take(&mut held, got.collect());
    }
    held
}

#[test]
#[ignore]
fn time_a_cold_tor_start() {
    let (Ok(cons), Ok(batch)) =
        (std::env::var("ANON_LIVE_CONSENSUS"), std::env::var("ANON_LIVE_MICRO"))
    else {
        panic!("ANON_LIVE_CONSENSUS and ANON_LIVE_MICRO name the two documents");
    };
    let (body, batch) = (std::fs::read(cons).unwrap(), std::fs::read(batch).unwrap());
    let (doc, took, top, held) = cost(|| parse(&body).expect("a consensus"));
    let n = doc.entries.len();
    println!("consensus, {} KiB, {n} relays", body.len() / 1024);
    println!(
        "  read            {:>9.2} ms  most {:>8.0} KiB  held {:>8.0} KiB",
        ms(took),
        kib(top),
        kib(held)
    );
    let (sample, took, top, _) = cost(|| {
        pieces(&batch)
            .into_iter()
            .filter_map(|(a, b)| {
                let _ = digest(&batch[a..b]);
                micro(&batch[a..b])
            })
            .collect::<Vec<_>>()
    });
    let batches = n.div_ceil(sample.len());
    println!(
        "a batch of {} microdescriptors, {} KiB; {batches} batches",
        sample.len(),
        batch.len() / 1024
    );
    println!("  read one        {:>9.2} ms  most {:>8.0} KiB", ms(took), kib(top));
    println!("  read all, about {:>9.2} ms", ms(took) * batches as f64);
    let digests: Vec<[u8; 32]> = doc.entries.iter().map(|e| e.microdesc_digest).collect();
    println!("every relay's microdescriptor held, {n}");
    let (before, took, top, held) = cost(|| held_one_by_one(&digests, &sample));
    println!(
        "  one by one      {:>9.2} ms  most {:>8.0} KiB  held {:>8.0} KiB",
        ms(took),
        kib(top),
        kib(held)
    );
    let (after, took, top, held) = cost(|| held_by_batch(&digests, &sample));
    println!(
        "  a batch at once {:>9.2} ms  most {:>8.0} KiB  held {:>8.0} KiB",
        ms(took),
        kib(top),
        kib(held)
    );
    let digests_of = |t: &[([u8; 32], Microdesc)]| t.iter().map(|e| e.0).collect::<Vec<_>>();
    assert_eq!(digests_of(&after), digests_of(&before), "the same table");
    assert_eq!(after.len(), n);
}
