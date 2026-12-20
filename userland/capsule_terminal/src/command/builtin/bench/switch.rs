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

//! The context switch, as a ping-pong of two threads of this process over
//! two notifications (benchmarks/os-latency/README.md, the O-K5 probe). A
//! yield with nothing else runnable returns without switching, so it says
//! nothing of a switch. A timed round is signal B then wait on A here, while
//! the partner waits on B then signals A: two switches, so the row is the
//! round halved. A process cannot pin a thread, so the row is one CPU only
//! on a machine booted with one, and the run that publishes it says so.

use core::sync::atomic::{AtomicBool, Ordering};

use nonos_bench_core::{measure, Overhead, Summary};
use nonos_libc::KIND_NOTIFICATION;
use nonos_libc::{cap_delete, mk_yield, ntf_signal, ntf_wait, object_new, WorkerSeat};

/// Rounds run before the timed ones, as the Linux probe it is paired with
/// runs them, so the two rows are read alike.
pub const WARM: usize = 1000;

/// The slots of the two notifications. The Terminal holds no other object
/// capability, and both are deleted before the probe returns.
const A: u32 = 1;
const B: u32 = 2;
/// The bit that ends the partner instead of starting another round.
const STOP: u64 = 1 << 1;
const GO: u64 = 1;
/// A wait that takes this long means the partner is gone; the round fails
/// rather than holding the Terminal.
const PATIENCE_NS: u64 = 1_000_000_000;

static SEAT: WorkerSeat = WorkerSeat::new();
static FAILED: AtomicBool = AtomicBool::new(false);

/// The partner: answer every signal on B with one on A, until STOP, or
/// until no signal comes, so the seat it holds always comes free.
fn partner(_: usize) {
    loop {
        let bits = ntf_wait(B, PATIENCE_NS).unwrap_or(STOP);
        let _ = ntf_signal(A, GO);
        if bits & STOP != 0 {
            return;
        }
    }
}

/// One round; after a failed one, nothing, so a partner that is gone costs
/// one wait and not one per round left.
fn round() {
    if FAILED.load(Ordering::Relaxed) {
        return;
    }
    if ntf_signal(B, GO) < 0 || ntf_wait(A, PATIENCE_NS).is_err() {
        FAILED.store(true, Ordering::Release);
    }
}

/// The round halved, or the reason nothing was measured.
pub fn switch(buf: &mut [u64], overhead: Overhead) -> Result<Summary, &'static str> {
    if object_new(KIND_NOTIFICATION, A) < 0 || object_new(KIND_NOTIFICATION, B) < 0 {
        let _ = (cap_delete(A), cap_delete(B));
        return Err("no notification could be made");
    }
    FAILED.store(false, Ordering::Release);
    let s = match SEAT.spawn(partner, 0) {
        Ok(_) => {
            (0..WARM).for_each(|_| round());
            let s = measure(buf, overhead, round);
            let _ = ntf_signal(B, STOP);
            let _ = ntf_wait(A, PATIENCE_NS);
            while SEAT.busy() {
                mk_yield();
            }
            Ok(s)
        }
        Err(_) => Err("no second thread could be started"),
    };
    let _ = (cap_delete(A), cap_delete(B));
    match s {
        Ok(_) if FAILED.load(Ordering::Acquire) => Err("the partner stopped answering"),
        Ok(s) => Ok(halved(s)),
        Err(why) => Err(why),
    }
}

/// One switch, from a round of two: every rank halves with the round.
fn halved(s: Summary) -> Summary {
    Summary { p50: s.p50 / 2, p95: s.p95 / 2, p99: s.p99 / 2, max: s.max / 2, ..s }
}
