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

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use nonos_bench_core::{measure, Overhead, Summary};
use nonos_libc::{call_refusal, ObjectCall, KIND_NOTIFICATION};
use nonos_libc::{cap_delete, mk_yield, ntf_signal, ntf_wait, object_new, WorkerSeat};

/// Rounds run before the timed ones, as the Linux probe it is paired with
/// runs them, so the two rows are read alike.
pub const WARM: usize = 1000;

/// The slots of the two notifications. The Terminal holds no other object
/// capability, and both are deleted before the probe returns; a slot the
/// probe could not make its notification in is left as it was.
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
/// The first refusal of a signal or a wait in the run (0 for none): the
/// kernel's errno, not a wait that ran out.
static SIGNAL_REFUSED: AtomicI64 = AtomicI64::new(0);
static WAIT_REFUSED: AtomicI64 = AtomicI64::new(0);
const ETIMEDOUT: i64 = -110;

/// Why nothing was measured: what failed, and when the kernel refused an
/// object call, its refusal in the words of nonos_libc (call_refusal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unmeasured {
    pub what: &'static str,
    pub refused: Option<&'static str>,
}

impl Unmeasured {
    const fn plain(what: &'static str) -> Self {
        Self { what, refused: None }
    }

    /// The line the Terminal shows for it: what failed, then the kernel's
    /// refusal in plain words when there was one.
    pub fn line(self) -> Vec<u8> {
        let mut line = [b"switch     ".as_slice(), self.what.as_bytes()].concat();
        if let Some(words) = self.refused {
            line.extend_from_slice(b": ");
            line.extend_from_slice(words.as_bytes());
        }
        line.extend_from_slice(b", nothing measured");
        line
    }
}

/// Keep `errno` in `at` unless a refusal is kept there already.
fn keep(at: &AtomicI64, errno: i64) {
    let _ = at.compare_exchange(0, errno, Ordering::AcqRel, Ordering::Acquire);
}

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
    let sent = ntf_signal(B, GO);
    if sent < 0 {
        keep(&SIGNAL_REFUSED, sent);
        FAILED.store(true, Ordering::Release);
        return;
    }
    if let Err(e) = ntf_wait(A, PATIENCE_NS) {
        if e != ETIMEDOUT {
            keep(&WAIT_REFUSED, e);
        }
        FAILED.store(true, Ordering::Release);
    }
}

/// Why a run whose rounds failed measured nothing: a refusal of the kernel
/// first, in its words, else the partner that stopped answering.
fn failed() -> Unmeasured {
    match (SIGNAL_REFUSED.load(Ordering::Acquire), WAIT_REFUSED.load(Ordering::Acquire)) {
        (e, _) if e < 0 => Unmeasured {
            what: "a signal was refused",
            refused: Some(call_refusal(ObjectCall::Signal, e)),
        },
        (_, e) if e < 0 => Unmeasured {
            what: "a wait was refused",
            refused: Some(call_refusal(ObjectCall::Wait, e)),
        },
        _ => Unmeasured::plain("the partner stopped answering"),
    }
}

/// The round halved, or the reason nothing was measured.
pub fn switch(buf: &mut [u64], overhead: Overhead) -> Result<Summary, Unmeasured> {
    // A slot that was not made here is not deleted: what the kernel refused
    // to make there may be held by the Terminal.
    let made = match object_new(KIND_NOTIFICATION, A) {
        e if e < 0 => e,
        _ => match object_new(KIND_NOTIFICATION, B) {
            e if e < 0 => {
                let _ = cap_delete(A);
                e
            }
            _ => 0,
        },
    };
    if made < 0 {
        return Err(Unmeasured {
            what: "no notification could be made",
            refused: Some(call_refusal(ObjectCall::New, made)),
        });
    }
    FAILED.store(false, Ordering::Release);
    SIGNAL_REFUSED.store(0, Ordering::Release);
    WAIT_REFUSED.store(0, Ordering::Release);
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
        Err(_) => Err(Unmeasured::plain("no second thread could be started")),
    };
    let _ = (cap_delete(A), cap_delete(B));
    match s {
        Ok(_) if FAILED.load(Ordering::Acquire) => Err(failed()),
        Ok(s) => Ok(halved(s)),
        Err(why) => Err(why),
    }
}

/// One switch, from a round of two: every rank halves with the round.
fn halved(s: Summary) -> Summary {
    Summary { p50: s.p50 / 2, p95: s.p95 / 2, p99: s.p99 / 2, max: s.max / 2, ..s }
}
