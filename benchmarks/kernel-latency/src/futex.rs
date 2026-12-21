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

//! A call and its reply between two threads of one process over a futex,
//! the Linux form nearest the NONOS endpoint call (KCAL to a server waiting
//! in KRCV, userland/capsule_spawn_proof/src/latency/ipc.rs): each side
//! sleeps in the kernel until the other wakes it, so one round is a wake and
//! a sleep on each side, never a spin. The server echoes the message, so a
//! reply that is not the call is caught and never timed as a fast one.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::*};
use std::sync::Arc;

use crate::raw::{futex_wait, futex_wake, pin_to};
use crate::stats::spread;
use crate::{Clock, ROUNDS, STOP};

/// `state` is CALL while a message waits for the server, REPLIED otherwise.
const CALL: u32 = 1;
const REPLIED: u32 = 2;

struct Rendezvous {
    state: AtomicU32,
    msg: AtomicU64,
    reply: AtomicU64,
}

/// Sleep until `state` is `want`.
fn wait_for(r: &Rendezvous, want: u32) -> Result<(), i64> {
    loop {
        let s = r.state.load(Acquire);
        if s == want {
            return Ok(());
        }
        futex_wait(&r.state, s)?;
    }
}

fn hand_over(r: &Rendezvous, to: u32) -> Result<(), i64> {
    r.state.store(to, Release);
    futex_wake(&r.state)
}

/// Echo every message back until `STOP`, which is answered and ends it.
fn serve(r: &Rendezvous) -> Result<(), i64> {
    loop {
        wait_for(r, CALL)?;
        let m = r.msg.load(Relaxed);
        r.reply.store(m, Relaxed);
        hand_over(r, REPLIED)?;
        if m == STOP {
            return Ok(());
        }
    }
}

fn call(r: &Rendezvous, m: u64) -> Result<u64, i64> {
    r.msg.store(m, Relaxed);
    hand_over(r, CALL)?;
    wait_for(r, REPLIED)?;
    Ok(r.reply.load(Relaxed))
}

/// The timed rounds and the stop, from the calling thread.
fn rounds(clock: &Clock, r: &Rendezvous) -> Result<Vec<u64>, String> {
    let mut ns = Vec::with_capacity(ROUNDS);
    for i in 0..2 * ROUNDS as u64 {
        let t0 = clock.now();
        let got = call(r, i);
        let t1 = clock.now();
        match got {
            Ok(v) if v == i => {}
            other => return Err(format!("call {i} returned {other:?}")),
        }
        if i >= ROUNDS as u64 {
            ns.push(clock.ns(t0, t1));
        }
    }
    match call(r, STOP) {
        Ok(STOP) => Ok(ns),
        other => Err(format!("stop answered {other:?}")),
    }
}

/// One run: the server on its own thread and the client on this one,
/// each pinned to its CPU when `cpus` names them (client, server).
pub(crate) fn exchange(clock: &Clock, cpus: Option<(usize, usize)>) -> Result<(u64, u64), String> {
    let r = Arc::new(Rendezvous {
        state: AtomicU32::new(REPLIED),
        msg: AtomicU64::new(0),
        reply: AtomicU64::new(0),
    });
    if let Some((client, _)) = cpus {
        pin_to(client).map_err(|e| format!("pin the client to CPU {client}: {e}"))?;
    }
    let peer = Arc::clone(&r);
    let server = std::thread::spawn(move || {
        if let Some((_, cpu)) = cpus {
            pin_to(cpu)?;
        }
        serve(&peer)
    });
    let ns = rounds(clock, &r);
    match (ns, server.join()) {
        (Ok(mut ns), Ok(Ok(()))) => Ok(spread(&mut ns)),
        (Err(e), _) => Err(e),
        (_, Ok(e)) => Err(format!("the server ended with {e:?}")),
        (_, Err(_)) => Err("the server thread panicked".into()),
    }
}
