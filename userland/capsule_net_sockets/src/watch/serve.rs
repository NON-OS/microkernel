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
//! The readiness push as this service runs it: client WATCH, UNWATCH and
//! ARM; net.core doorbells about the transports under its sockets; and
//! the doorbells it rings in its clients' threads (fan.rs has the rules).
//!
//! A client names the thread to ring, which must be a thread of its own
//! process (MkThreadGroup), so no client can have this service write into
//! the inbox of another process. A doorbell is taken only from the process
//! serving net.tcp, by the sender the kernel stamps.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{mk_ipc_send_to_pid, mk_syscall_raw};
use spin::Mutex;

use super::body;
use super::doorbell::{ENTRY, HEADER, MAX_ENTRIES};
use super::doorbell_read::{decode_header, entry};
use super::fan::{token_of, Fan, Sent};
use super::table::Refused;
use crate::clients::watch as core;
use crate::protocol::{
    E_BAD_KIND, E_BAD_LEN, E_BAD_WAITER, E_NOT_BOUND, E_NOT_CONNECTED, E_NO_HANDLE, E_NO_TRANSPORT,
    E_TABLE_FULL,
};
use crate::sockets::{Kind, Socket, SocketKey, SOCKETS, TABLE_CAP};
use crate::state;

/// The port of this service (Capsule.mk), which its doorbells name.
const PORT: u32 = 4460;
const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;
/// MkIpcSendToPid answers that mean the thread will never take one.
const ERRNO_PERM: i64 = -1;
const ERRNO_NOENT: i64 = -2;
/// Rounds of net.core ARM a doorbell `more` may take: its table holds
/// fewer watches than one doorbell carries, so one round is all it uses.
const CORE_ROUNDS: usize = 4;

static FAN: Mutex<Fan<TABLE_CAP>> = Mutex::new(Fan::new());
/// The seq of a net.core doorbell whose ARM failed, to send again.
static CORE_ARM: Mutex<Option<u64>> = Mutex::new(None);

fn group_of(pid: u32) -> Option<u32> {
    u32::try_from(mk_syscall_raw(THREAD_GROUP, [u64::from(pid), 0, 0, 0, 0, 0])).ok()
}

/// Whether `waiter` is a live thread of `sender` process.
fn same_process(sender: u32, waiter: u32) -> bool {
    matches!((group_of(sender), group_of(waiter)), (Some(a), Some(b)) if a == b && a != 0)
}

/// WATCH from `sender`: the socket level now, or the errno.
pub fn watch(sender: u32, body: &[u8]) -> Result<u8, u16> {
    let (handle, interest, token, waiter) = body::watch(body).ok_or(E_BAD_LEN)?;
    if interest & 0x03 == 0 || interest & !0x03 != 0 {
        return Err(E_BAD_LEN);
    }
    let key = SocketKey { pid: sender, handle };
    let sock = SOCKETS.with(key, |s| *s).ok_or(E_NO_HANDLE)?;
    if !same_process(sender, waiter) {
        return Err(E_BAD_WAITER);
    }
    // the answer of the net.core is the level both hops arm from, so nothing can
    // rise between the two.
    let mut level = below(&sock, interest)?;
    // Bytes a peek holds are readable now, though the transport has none, and
    // so is a shut read half, which reads as the end.
    let shut_read =
        crate::server::handlers::shut::halves(key) & crate::server::handlers::shut::READ;
    if crate::server::handlers::held::len(key) > 0 || shut_read != 0 {
        level |= interest & super::table::READ;
    }
    FAN.lock().watch(key, interest, token, waiter, level).map_err(|r| {
        unwatch_below(&sock);
        match r {
            Refused::BadInterest => E_BAD_LEN,
            Refused::Full => E_TABLE_FULL,
        }
    })
}

fn below(sock: &Socket, interest: u8) -> Result<u8, u16> {
    let token = token_of(sock.key);
    match sock.kind {
        // The level of a tunnel is this service (tunnel/pump.rs tells its rises).
        Kind::Stream if sock.tunnel => Ok(sock.tunnel_level & interest),
        Kind::Stream if sock.transport_handle != 0 => {
            core::watch_tcp(state::tcp(), sock.transport_handle, interest, token)
                .map_err(|_| E_NO_TRANSPORT)
        }
        Kind::Datagram => match sock.local {
            Some(l) => {
                core::watch_udp(state::udp(), l.port, interest, token).map_err(|_| E_NO_TRANSPORT)
            }
            None => Err(E_NOT_BOUND),
        },
        Kind::Mixnet => Err(E_BAD_KIND),
        _ => Err(E_NOT_CONNECTED),
    }
}

fn unwatch_below(sock: &Socket) {
    let _ = match sock.kind {
        Kind::Stream if sock.transport_handle != 0 => {
            core::unwatch_tcp(state::tcp(), sock.transport_handle)
        }
        Kind::Datagram => match sock.local {
            Some(l) => core::unwatch_udp(state::udp(), l.port),
            None => Ok(()),
        },
        _ => Ok(()),
    };
}

/// UNWATCH from `sender`, or (`below` false) a socket closing, whose
/// transport close ends the watch of net.core on it.
pub fn unwatch(sock: &Socket, below: bool) {
    FAN.lock().unwatch(sock.key);
    if below {
        unwatch_below(sock);
    }
}

/// An op on `key` answered "nothing now" in `dir`: its next rise is news.
pub fn rearm_after(key: SocketKey, dir: u8) {
    FAN.lock().rearm(key, dir);
}

/// ARM from `tid`: the length of the reply in `out`.
pub fn arm(tid: u32, body: &[u8], out: &mut [u8]) -> Result<usize, u16> {
    let seq = body::arm(body).ok_or(E_BAD_LEN)?;
    Ok(FAN.lock().arm(tid, seq, PORT, out))
}

/// A message from `sender` that is the doorbell of net.core: taken, fanned
/// out, and true. Anything else is false and goes to the request path.
pub fn from_core(sender: u32, msg: &[u8]) -> bool {
    if sender == 0 || sender != state::core_pid() {
        return false;
    }
    let Ok(h) = decode_header(msg) else { return false };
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
    FAN.lock().ring(due, PORT, &mut buf, |tid, msg| {
        match mk_ipc_send_to_pid(tid, msg.as_ptr(), msg.len()) {
            n if n >= 0 => Sent::Delivered,
            ERRNO_NOENT | ERRNO_PERM => Sent::Gone,
            _ => Sent::Busy,
        }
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
