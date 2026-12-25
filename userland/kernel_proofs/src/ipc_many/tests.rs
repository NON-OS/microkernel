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

use std::time::{Duration, Instant};

use super::{endpoint_calls, held, inbox_calls, Seen, HEAP_256M, STRETCH};
use crate::proofs_2::inbox_budget::budget::{cost, total_cap};

/// The capacity an inbox is made with, as registry.rs sets it.
const DEFAULT_INBOX_CAPACITY: usize = 1024;
const SENDERS: usize = 50;
/// Rounds a run takes in the suite; tools/ipc_many.py runs each for
/// NONOS_IPC_MANY_SECONDS of the host's time instead.
const ROUNDS: u64 = 40_000;

/// How long a run goes on: ROUNDS, or the seconds the tool asks for.
fn keep() -> impl FnMut(u64) -> bool {
    let secs = std::env::var("NONOS_IPC_MANY_SECONDS").ok().and_then(|s| s.parse::<u64>().ok());
    let start = Instant::now();
    move |r| match secs {
        Some(s) => r % 256 != 0 || start.elapsed() < Duration::from_secs(s),
        None => r < ROUNDS,
    }
}

/// One line per run, read by tools/ipc_many.py.
fn print(path: &str, s: &Seen) {
    let calls = s.calls.iter().copied();
    std::println!(
        "ipc_many: {path} senders {} rounds {} | wait median {} most {} | calls least {} most {} | queued most {} held most {} | refused {}",
        s.calls.len(),
        s.rounds,
        s.median(),
        s.worst(),
        calls.clone().min().unwrap_or(0),
        calls.max().unwrap_or(0),
        s.queued.iter().max().unwrap_or(&0),
        s.held.iter().max().unwrap_or(&0),
        s.refused
    );
}

/// No sender waits past ten times the median, every sender gets its turn,
/// and what is queued and held over the second half of the run is no more
/// than over the first.
fn fair_and_flat(s: &Seen) {
    let n = s.calls.len() as u64;
    assert_eq!(s.refused, 0, "a call was refused");
    assert!(s.median() > 0);
    assert!(
        s.worst() <= 10 * s.median(),
        "a sender waited {} rounds, the median {}",
        s.worst(),
        s.median()
    );
    let least = *s.calls.iter().min().unwrap();
    assert!(
        least >= s.rounds / (2 * n),
        "a sender finished only {least} calls in {} rounds",
        s.rounds
    );
    let half = s.queued.len() / 2;
    assert!(half >= 2, "the run spans {} stretches", s.queued.len());
    let most = |v: &[usize]| v.iter().copied().max().unwrap_or(0);
    assert!(most(&s.queued[half..]) <= most(&s.queued[1..half]), "the queue grew: {:?}", s.queued);
    assert!(most(&s.held[half..]) <= most(&s.held[1..half]), "what is held grew: {:?}", s.held);
    assert!(most(&s.queued) <= n as usize, "more queued than there are senders");
}

/// The heap of a 256 MiB machine, as the kernel sizes it, and the total its
/// inboxes are held to.
#[test]
fn the_heap_is_sized_as_the_kernel_sizes_it() {
    let c = include_str!("../../../../src/memory/heap/constants.rs");
    for line in [
        "pub const BOOTSTRAP_HEAP_SIZE: usize = 64 * 1024 * 1024;",
        "pub const SECOND_REGION_MIN: usize = 32 * 1024 * 1024;",
        "// RAM and reached through the directmap: an eighth of the machine's RAM, at",
    ] {
        assert!(c.contains(line), "heap constants no longer have: {line}");
    }
    assert_eq!(HEAP_256M, (64 << 20) + ((256usize << 20) / 8).max(32 << 20));
    assert_eq!(total_cap(HEAP_256M), 48 << 20);
}

/// Fifty processes call one service through its inbox: each waits about as
/// long as the others, and the inbox never holds more than one call each.
#[test]
fn fifty_callers_through_an_inbox_wait_alike() {
    let s = inbox_calls(SENDERS, DEFAULT_INBOX_CAPACITY, total_cap(HEAP_256M), keep());
    print("inbox", &s);
    fair_and_flat(&s);
    assert!(*s.held.iter().max().unwrap() <= SENDERS * cost(64));
    // One call in turn from each: the service takes one a round.
    assert!(s.median() as usize <= SENDERS + 1);
}

/// Fifty processes call one service through an endpoint: each waits about
/// as long as the others, at most one thread each waits on it, and the
/// core holds no more for it at the end than after the first round.
#[test]
fn fifty_callers_through_an_endpoint_wait_alike() {
    let (s, h) = endpoint_calls(SENDERS, keep());
    print("endpoint", &s);
    fair_and_flat(&s);
    assert!(s.held.iter().all(|&e| e == held(&h)), "the core's tables changed size: {:?}", s.held);
    assert!(s.median() as usize <= 2 * SENDERS + 2);
    // The clock counts each step, a few a call.
    assert!(
        h.clock <= 8 * (s.rounds + 1) * (SENDERS as u64 + 1),
        "clock {} in {} rounds",
        h.clock,
        s.rounds
    );
}

/// The stretches the growth is read over are long enough to hold many
/// calls of every sender.
#[test]
fn a_stretch_holds_many_turns_of_every_sender() {
    assert!(STRETCH >= 8 * 2 * SENDERS as u64);
    assert!(ROUNDS >= 8 * STRETCH);
}
