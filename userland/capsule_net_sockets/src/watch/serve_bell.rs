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

//! The doorbell side of the readiness push: the doorbell of net.core taken
//! and fanned out, readiness found here told, the ARM of net.core sent again
//! when it failed, and the doorbells rung in the threads of clients.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::ipc_send_to_pid;

use super::super::doorbell::{ENTRY, HEADER, MAX_ENTRIES};
use super::super::doorbell_read::{decode_header, entry};
use super::super::fan::{token_of, Sent};
use super::{CORE_ARM, FAN, PORT};
use crate::clients::watch as core;
use crate::sockets::{SocketKey, TABLE_CAP};
use crate::state;

/// MkIpcSendToPid answers that mean the thread will never take one.
const ERRNO_PERM: i64 = -1;
const ERRNO_NOENT: i64 = -2;
/// Rounds of net.core ARM a doorbell `more` may take: its table holds
/// fewer watches than one doorbell carries, so one round is all it uses.
const CORE_ROUNDS: usize = 4;

/// A message from `sender` that is the doorbell of net.core: taken, fanned
/// out, and true. Anything else is false and goes to the request path.
pub fn from_core(sender: u32, msg: &[u8]) -> bool {
    // The header first: a request from a client is not asked of the registry.
    let Ok(h) = decode_header(msg) else { return false };
    if !state::is_core(sender) {
        return false;
    }
    let mut due = Vec::new();
    for i in 0..h.count {
        if let Some(e) = entry(msg, &h, i) {
            told(e.token, e.bits, &mut due);
        }
    }
    arm_core(h.seq, &mut due);
    ring(&due);
    true
}

/// Readiness this service found itself, a tunnel (tunnel/pump.rs), told
/// to its watcher as the doorbell of the net.core is.
pub fn tell(key: SocketKey, bits: u8) {
    let mut due = Vec::new();
    told(token_of(key), bits, &mut due);
    ring(&due);
}

fn told(token: u64, bits: u8, due: &mut Vec<u32>) {
    let rung = FAN.lock().told(token, bits);
    if let Some(tid) = rung {
        if !due.contains(&tid) {
            due.push(tid);
        }
    }
}

/// ARM net.core doorbell `seq`, and take what its reply carries.
fn arm_core(mut seq: u64, due: &mut Vec<u32>) {
    let mut buf = vec![0u8; HEADER + MAX_ENTRIES * ENTRY];
    for _ in 0..CORE_ROUNDS {
        let Ok(n) = core::arm(state::tcp(), seq, &mut buf) else {
            // Owed: sent again next turn, or net.core sends no more.
            *CORE_ARM.lock() = Some(seq);
            return;
        };
        let Ok(h) = decode_header(&buf[..n]) else { return };
        for i in 0..h.count {
            if let Some(e) = entry(&buf[..n], &h, i) {
                told(e.token, e.bits, due);
            }
        }
        if !h.more {
            return;
        }
        seq = 0;
    }
}

fn ring(due: &[u32]) {
    let mut buf = vec![0u8; HEADER + TABLE_CAP * ENTRY];
    FAN.lock().ring(due, PORT, &mut buf, |tid, msg| match ipc_send_to_pid(tid, msg) {
        n if n >= 0 => Sent::Delivered,
        ERRNO_NOENT | ERRNO_PERM => Sent::Gone,
        _ => Sent::Busy,
    });
}

/// Whether a retry is owed: a waiter full inbox, or the ARM of the net.core.
pub fn owed() -> bool {
    let fan = FAN.lock().owes();
    fan || CORE_ARM.lock().is_some()
}

/// The retries of one turn.
pub fn settle() {
    let mut due = Vec::new();
    // Taken before the call: arm_core sets it again if this one fails.
    let owed = CORE_ARM.lock().take();
    if let Some(seq) = owed {
        arm_core(seq, &mut due);
    }
    ring(&due);
}
