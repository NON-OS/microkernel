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

//! The shared state of the sender: the queue, the clocks and their rates, the
//! sessions owed a failure, the count of what left, and the draws a tick takes.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicI64, AtomicU64, AtomicU8, Ordering};

use nonos_libc::mk_uptime_ms;
use spin::Mutex;

use super::done::Done;
use super::queue::Queue;
use crate::crypto::random::fill_random;
use crate::mixnet::cover_clock::Clocks;
use crate::trace;

pub(super) static QUEUE: Mutex<Queue<Done>> = Mutex::new(Queue::new());
pub(super) static CLOCKS: Mutex<Option<Clocks>> = Mutex::new(None);
pub(super) static PROFILE: AtomicU8 = AtomicU8::new(0);
/// Sessions whose frames were dropped unwritten, told on their next send.
pub(super) static FAILED: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());

/// Packets out since the last minute line: real, drop cover, loop cover.
pub(super) static SENT: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
static SAID_MS: AtomicI64 = AtomicI64::new(0);
const SAY_EVERY_MS: i64 = 60_000;

/// Once a minute while the link is up, what left: the line the project reads
/// to see the clocks running and cover leaving while nobody uses the link.
pub(super) fn say_minute() {
    let now = mk_uptime_ms();
    if now - SAID_MS.load(Ordering::Relaxed) < SAY_EVERY_MS {
        return;
    }
    SAID_MS.store(now, Ordering::Relaxed);
    let [real, drop, looped] = [0, 1, 2].map(|i| SENT[i].swap(0, Ordering::Relaxed));
    trace::say_two(b"sender minute: real, cover", real, drop + looped);
    trace::say_two(b"sender minute: drop cover, loop cover", drop, looped);
    let counts = trace::tally::take();
    if trace::tally::worth_saying(&counts) {
        trace::say_counts(b"minute in: gateway took, frames, pushes", &counts[..3]);
        trace::say_counts(b"minute back: cover acks, own loops, unopened, unheard", &counts[3..]);
    }
}

pub(super) fn random() -> u64 {
    let mut b = [0u8; 8];
    // A failed draw leaves zeros, which exp_delay_ns reads as its longest
    // gap: the clock slows, it never fires early.
    let _ = fill_random(&mut b);
    u64::from_le_bytes(b)
}

pub(super) fn now_ns() -> u64 {
    (mk_uptime_ms().max(0) as u64).saturating_mul(1_000_000)
}
