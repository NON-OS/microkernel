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

//! An endpoint call and its reply between two threads of this process,
//! through the calls of the capability core (KNEW, KCAL, KRCV, KRPY): the server
//! waits in receive, each call meets it and waits for the reply, and the
//! server answers and waits again in one call. The kernel joins every thread
//! it starts to the table of its process, so both name the endpoint by one slot.

use super::clock::Clock;
use super::{spread, ROUNDS};
use crate::raw::{tag4, trap};

const KNEW: u64 = tag4(b"KNEW");
const KCAL: u64 = tag4(b"KCAL");
const KRCV: u64 = tag4(b"KRCV");
const KRPY: u64 = tag4(b"KRPY");
const KIND_ENDPOINT: u64 = 3;
/// The slot the endpoint is made in; this capsule makes no other object.
const SLOT: u64 = 1;
const FOREVER: u64 = u64::MAX;
const STOP: &[u8; 4] = b"stop";

/// Echo every message back until `STOP`, which is answered and ends it.
fn serve() -> i64 {
    let (mut buf, mut out, mut info) = ([0u8; 16], [0u8; 16], [0u64; 2]);
    let (b, i) = (buf.as_mut_ptr() as u64, info.as_mut_ptr() as u64);
    let mut r = trap(KRCV, [SLOT, b, 16, i, FOREVER, 0]);
    while r >= 0 {
        let n = r as usize;
        out[..n].copy_from_slice(&buf[..n]);
        if &buf[..n] == STOP {
            return trap(KRPY, [0, out.as_ptr() as u64, n as u64, 0, 0, 0]);
        }
        r = trap(KRPY, [SLOT, out.as_ptr() as u64, n as u64, b, 16, i]);
    }
    r
}

fn call(msg: &[u8], reply: &mut [u8; 16]) -> i64 {
    trap(KCAL, [SLOT, msg.as_ptr() as u64, msg.len() as u64, reply.as_mut_ptr() as u64, 16, 0])
}

pub(super) fn call_reply(clock: &Clock) -> Result<(u64, u64), String> {
    let made = trap(KNEW, [KIND_ENDPOINT, SLOT, 0, 0, 0, 0]);
    if made < 0 {
        return Err(format!("MkObjNew returned {made}"));
    }
    let server = std::thread::spawn(serve);
    let (mut reply, mut ns) = ([0u8; 16], Vec::with_capacity(ROUNDS));
    for i in 0..2 * ROUNDS {
        let msg = (i as u64).to_le_bytes();
        let t0 = clock.now();
        let r = call(&msg, &mut reply);
        let t1 = clock.now();
        if r != 8 || reply[..8] != msg {
            return Err(format!("call {i} returned {r}"));
        }
        if i >= ROUNDS {
            ns.push(clock.ns(t0, t1));
        }
    }
    let stopped = call(STOP, &mut reply);
    match server.join() {
        Ok(r) if stopped == 4 && r >= 0 => Ok(spread(&mut ns)),
        Ok(r) => Err(format!("stop answered {stopped}, the server ended with {r}")),
        Err(_) => Err("the server thread panicked".into()),
    }
}
