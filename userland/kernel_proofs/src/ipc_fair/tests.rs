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

use super::{run, Inbox, Seen, CLIENT, FLOODER, INPUT};

/// The capacity an inbox is made with, as registry.rs sets it.
const DEFAULT_INBOX_CAPACITY: usize = 1024;

const IDLE: u64 = 2_000;
const FLOOD: u64 = 20_000;
/// Rounds measured after the flood has drained.
const AFTER: u64 = 2_000;
/// An input event every this many rounds.
const EVERY: u64 = 4;

fn most(v: &[u64]) -> u64 {
    v.iter().copied().max().unwrap_or(0)
}

fn median(v: &[u64]) -> u64 {
    let mut s = v.to_vec();
    s.sort_unstable();
    s.get(s.len() / 2).copied().unwrap_or(0)
}

/// The turns a message waits at most under the flood: ahead of it the
/// flooder's half of the slots, and the input events sent while it waits,
/// with the service taking `rate` a turn.
fn bound(capacity: usize, rate: usize) -> u64 {
    let share = (capacity / 2) as u64 + 2;
    (share * EVERY).div_ceil(rate as u64 * EVERY - 1)
}

/// One line per run, read by tools/ipc_fair.py.
fn print(capacity: usize, rate: usize, s: &Seen) {
    let w = bound(capacity, rate);
    let phase = |from: u64, to: u64| {
        let (t, i) = s.sent_in(from, to);
        format!("trip {}/{} input {}/{}", median(&t), most(&t), median(&i), most(&i))
    };
    std::println!(
        "ipc_fair: capacity {capacity} rate {rate} bound {w} | idle {} | flood {} | after {} | refused {} flood taken {}",
        phase(0, IDLE),
        phase(IDLE, IDLE + FLOOD),
        phase(IDLE + FLOOD + 2 * w, u64::MAX),
        s.refused,
        s.flood
    );
}

/// The model is the kernel inbox: admitted while it holds fewer than its
/// capacity and the budget admits, kept first in first out.
#[test]
fn the_model_queues_as_the_kernel_inbox() {
    let traffic = include_str!("../../../../src/ipc/nonos_inbox/inbox/traffic.rs");
    for line in [
        "let admitted = q.msgs.len() < self.capacity && {",
        "q.held.admit_with(bytes, cap, groups, sender, own, charge(&msg))",
        "q.msgs.push_back((msg, sender, own));",
        "let (msg, sender, own) = q.msgs.pop_front()?;",
        "q.held.release_with(bytes, groups, sender, own, charge(&msg));",
    ] {
        assert!(traffic.contains(line), "traffic.rs no longer has: {line}");
    }
    let registry = include_str!("../../../../src/ipc/nonos_inbox/registry.rs");
    assert!(registry.contains("pub const DEFAULT_INBOX_CAPACITY: usize = 1024;"));
    let mut inbox = Inbox::new(8);
    for i in 0..4 {
        assert!(inbox.send(FLOODER, 16, i));
    }
    assert!(!inbox.send(FLOODER, 16, 4), "one sender holds half the slots");
    assert!(inbox.send(CLIENT, 16, 5) && inbox.send(INPUT, 16, 6));
    let order: std::vec::Vec<u32> = core::iter::from_fn(|| inbox.take().map(|m| m.0)).collect();
    assert_eq!(order, [FLOODER, FLOODER, FLOODER, FLOODER, CLIENT, INPUT]);
    assert_eq!(inbox.len(), 0);
    assert!(inbox.send(FLOODER, 16, 7), "a taken message gives its slot back");
}

/// The desktop's input goes into the input ring of the surface registry,
/// not into an inbox, so a flood of IPC cannot fill it.
#[test]
fn desktop_input_takes_no_inbox() {
    let post = include_str!("../../../../src/kernel_core/surface_registry/input_ring/post.rs");
    assert!(post.contains("push(&mut RING.lock(), ev)?;"));
    assert!(!post.contains("nonos_inbox") && !post.contains("try_enqueue"));
    let syscall = include_str!("../../../../src/syscall/dispatch/router/input_ops/do_post.rs");
    assert!(syscall.contains("match post_input_from(pid, ev) {"));
    assert!(!syscall.contains("nonos_inbox"));
}

/// Idle, a call comes back within two rounds and an input event is taken
/// within one: a call and an event sent the same round wait one for the
/// other.
#[test]
fn idle_a_call_takes_two_rounds_at_most() {
    let s = run(DEFAULT_INBOX_CAPACITY, 1, EVERY, IDLE, 0, 0);
    let (t, i) = s.sent_in(0, IDLE);
    assert_eq!(s.refused, 0);
    assert!(t.len() as u64 >= IDLE / 2 && i.len() as u64 >= IDLE / EVERY - 1);
    assert!(most(&t) <= 2 && most(&i) <= 1, "idle trip {} input {}", most(&t), most(&i));
}

/// Under a flooder that sends every turn until refused, the client's calls
/// and the input events are never refused and wait no longer than the
/// bound, however long the flood; and what is sent once the flood has
/// drained is as fast as idle.
fn flood_bounded(capacity: usize, rate: usize) {
    let w = bound(capacity, rate);
    let s = run(capacity, rate, EVERY, IDLE, FLOOD, 2 * w + AFTER);
    print(capacity, rate, &s);
    assert_eq!(s.refused, 0, "a sender beside the flooder was refused");
    let (idle_t, idle_i) = s.sent_in(0, IDLE);
    let (t, i) = s.sent_in(IDLE, IDLE + FLOOD);
    assert!(most(&t) <= w && most(&i) <= w, "flood trip {} input {} bound {w}", most(&t), most(&i));
    // The client is not starved: it gets a call through every `w` rounds.
    assert!(t.len() as u64 >= FLOOD / (w + 1), "{} calls in the flood", t.len());
    assert!(i.len() as u64 >= FLOOD / EVERY - w / EVERY - 1, "{} events in the flood", i.len());
    assert!(s.flood > 0);
    // Once drained: back to idle. The inbox holds at most twice the
    // flooder's share and the service empties it as fast as the bound's.
    let (a_t, a_i) = s.sent_in(IDLE + FLOOD + 2 * w, u64::MAX);
    assert!(!a_t.is_empty() && !a_i.is_empty());
    assert!(
        most(&a_t) <= most(&idle_t) && most(&a_i) <= most(&idle_i),
        "after trip {} input {}",
        most(&a_t),
        most(&a_i)
    );
}

#[test]
fn a_flood_does_not_starve_the_other_senders() {
    flood_bounded(DEFAULT_INBOX_CAPACITY, 1);
}

#[test]
fn the_bound_follows_the_inbox_and_the_service_rate() {
    for capacity in [16, 64, 256, 4096] {
        for rate in [1, 2, 8] {
            flood_bounded(capacity, rate);
        }
    }
}
