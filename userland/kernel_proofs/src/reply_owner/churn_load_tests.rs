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

//! The service registry under churn (src/services/registry.rs, with the
//! real unregister.rs over the list of table.rs): 1,000 services start and
//! end on eight threads, each thread the services of its own, up to forty
//! of them live at once, so the list of 256 fills and a start is refused
//! until one of the thread's own ends; each waits for the others once it
//! has started 32, so the list is full then on one core as on many. Between each start the thread looks
//! up services of every thread by name and by port. A lookup gives the
//! endpoint under the name or port asked, of a run of that service, never
//! one of a run whose end was over before the lookup began; a service
//! ended can start again; an end takes its one endpoint. At the end the
//! list is empty, and every byte any thread took is back.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use super::error::RegError;
use super::lookup_load_tests::{lookup, lookup_port, register};
use super::table::{clear, ENDPOINTS, IN_USE};
use super::unregister::unregister_endpoints_for_pid;
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const SERVICES: u32 = 1_000;
const THREADS: u32 = 8;
const RUNS: u32 = 20;
/// How many of its services a thread keeps live at once: eight threads
/// together would hold more than the list's 256.
const LIVE: usize = 40;
/// `MAX_SERVICES` of registry.rs.
const MAX_SERVICES: usize = 256;
const LOOKS: u64 = 4;
/// The starts of each thread that fill the list between them.
const FILL: usize = MAX_SERVICES / THREADS as usize;

fn name(s: u32) -> String {
    format!("churn.test.{s}")
}
fn port(s: u32) -> u32 {
    20_000 + s
}
/// Run `r` of service `s`: a pid no other run has.
fn pid(s: u32, r: u32) -> u32 {
    1 + r * SERVICES + s
}
fn service_of(pid: u32) -> u32 {
    (pid - 1) % SERVICES
}

/// When each run's end was over, on one clock every thread reads; 0 for
/// a run not ended.
struct Ends {
    clock: AtomicU64,
    at: Vec<AtomicU64>,
    /// Where every thread waits after its first `FILL` starts, the list
    /// then full: the next start is refused however the threads were run.
    full: Barrier,
}

/// What a thread saw: refusals of a full list, lookups that found a
/// service, and what went wrong.
#[derive(Default)]
struct Seen {
    full: usize,
    found: usize,
    faults: Vec<String>,
}

fn end(p: u32, ends: &Ends, seen: &mut Seen) {
    let gone = unregister_endpoints_for_pid(p);
    if gone != 1 {
        seen.faults.push(format!("the end of pid {p} took {gone} endpoints"));
    }
    let at = ends.clock.fetch_add(1, Ordering::SeqCst) + 1;
    ends.at[p as usize].store(at, Ordering::SeqCst);
}

/// One lookup of service `s`, by name or by port as `r` picks.
fn look(s: u32, r: u64, ends: &Ends, seen: &mut Seen) {
    let began = ends.clock.load(Ordering::SeqCst);
    let (n, p) = (name(s), port(s));
    let Some(e) = (if r % 2 == 0 { lookup(&n) } else { lookup_port(p) }) else { return };
    seen.found += 1;
    if e.name != n || e.port != p || service_of(e.pid) != s {
        seen.faults
            .push(format!("asked {n} at {p}, got {} at {} of pid {}", e.name, e.port, e.pid));
    }
    let end = ends.at[e.pid as usize].load(Ordering::SeqCst);
    if end != 0 && end <= began {
        seen.faults.push(format!("{n} gave pid {}, whose end was over at {end}", e.pid));
    }
}

/// Thread `t`: `runs` runs of each of its services.
fn churn(t: u32, runs: u32, ends: &Ends) -> Seen {
    let mut seen = Seen::default();
    let mut live: std::collections::VecDeque<u32> =
        std::collections::VecDeque::with_capacity(LIVE + 1);
    let mut starts = 0;
    let mut rng = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(u64::from(t) + 1);
    for r in 0..runs {
        for s in (t..SERVICES).step_by(THREADS as usize) {
            let p = pid(s, r);
            let since = Instant::now();
            loop {
                match register(&name(s), port(s), p) {
                    Ok(()) => break,
                    Err(RegError::Full) => {
                        seen.full += 1;
                        match live.pop_front() {
                            Some(old) => end(old, ends, &mut seen),
                            // The list is full of other threads' services:
                            // theirs end as they go on, so this one waits.
                            None if since.elapsed() < Duration::from_secs(10) => {
                                thread::yield_now()
                            }
                            None => {
                                seen.faults.push(format!("pid {p}: the list stayed full for 10 s"));
                                return seen;
                            }
                        }
                    }
                    Err(e) => {
                        seen.faults.push(format!("pid {p}: {} refused: {e:?}", name(s)));
                        break;
                    }
                }
            }
            live.push_back(p);
            starts += 1;
            if starts == FILL {
                ends.full.wait();
            }
            if live.len() > LIVE {
                let old = live.pop_front().unwrap();
                end(old, ends, &mut seen);
            }
            for _ in 0..LOOKS {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                look((rng % u64::from(SERVICES)) as u32, rng >> 32, ends, &mut seen);
            }
        }
    }
    while let Some(old) = live.pop_front() {
        end(old, ends, &mut seen);
    }
    seen
}

/// `runs` runs of every service on eight threads: what they saw together,
/// and the bytes not given back, summed over every thread.
fn on_threads(runs: u32, ends: &Arc<Ends>) -> (Seen, i64) {
    let start = live_bytes();
    let threads: Vec<_> = (0..THREADS)
        .map(|t| {
            let ends = Arc::clone(ends);
            thread::spawn(move || {
                let bytes = live_bytes();
                let seen = churn(t, runs, &ends);
                let moved = live_bytes() - bytes;
                (seen, moved)
            })
        })
        .collect();
    let mut all = Seen::default();
    let mut moved = 0;
    for t in threads {
        let (s, b) = t.join().unwrap();
        all.full += s.full;
        all.found += s.found;
        all.faults.extend(s.faults);
        moved += b;
    }
    (all, live_bytes() - start + moved)
}

#[test]
fn a_thousand_services_starting_and_ending_on_eight_threads_leave_nothing() {
    let _one = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    clear();
    // The list is as long as it can be from the start, as a kernel's stays
    // once it has held its most: its room is not what this counts.
    ENDPOINTS.lock().reserve(MAX_SERVICES);
    let at = (0..=pid(SERVICES - 1, RUNS - 1)).map(|_| AtomicU64::new(0)).collect();
    let ends =
        Arc::new(Ends { clock: AtomicU64::new(0), at, full: Barrier::new(THREADS as usize) });
    // Where the standard library puts its locks on the heap (macOS), the
    // barrier takes its two at its first use and keeps them: used once here,
    // before anything is counted.
    thread::scope(|s| (0..THREADS).for_each(|_| drop(s.spawn(|| ends.full.wait()))));
    // A run with no runs: what starting and ending the threads alone moves
    // between their counts.
    let (_, threads) = on_threads(0, &ends);
    let (seen, kept) = on_threads(RUNS, &ends);
    assert!(
        seen.faults.is_empty(),
        "{} faults, the first: {:?}",
        seen.faults.len(),
        &seen.faults[..seen.faults.len().min(5)]
    );
    assert!(ENDPOINTS.lock().is_empty(), "endpoints left after every service ended");
    assert!(seen.full > 0, "the list never filled: no start was refused");
    assert!(seen.found > 0, "no lookup found a service");
    assert_eq!(kept, threads, "{} bytes were not given back", kept - threads);
    let ended = ends.at.iter().filter(|a| a.load(Ordering::SeqCst) != 0).count();
    assert_eq!(ended, (SERVICES * RUNS) as usize, "every run started and ended");
}
