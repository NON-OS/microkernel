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

//! net.sockets' readiness push end to end through its own source: client
//! WATCH, UNWATCH and ARM, the doorbells of the net.core taken and ARMed, and the
//! doorbells it rings in client threads, with every send kept by the shim.

use nonos_libc::take_sent;

use crate::sockets::{Kind, SocketKey, SOCKETS};
use crate::watch::doorbell::{encode, ENTRY, HEADER};
use crate::watch::doorbell_read::{decode_header, entry};
use crate::watch::serve;
use crate::watch::table::Ready;

mod arm;
mod loopback;
mod retry;
mod watch;
mod world;

const NTCP: u32 = 0x4E54_4350;

const NUDP: u32 = 0x4E55_4450;

const CORE: u32 = 40;

/// A client process, its socket thread and its waiter thread.
const APP: u32 = 500;

const WAITER: u32 = 501;

fn doorbell(seq: u64, entries: &[Ready]) -> Vec<u8> {
    let mut buf = vec![0u8; HEADER + entries.len() * ENTRY];
    let n = encode(4476, seq, false, entries, &mut buf).unwrap();
    buf.truncate(n);
    buf
}

fn stream(pid: u32, transport: u32) -> SocketKey {
    let key = SOCKETS.open(pid, Kind::Stream).expect("a socket");
    SOCKETS.with(key, |s| s.transport_handle = transport).expect("held");
    key
}

fn watch_body(handle: u32, interest: u8, token: u64, waiter: u32) -> Vec<u8> {
    let mut b = vec![0u8; 20];
    b[0..4].copy_from_slice(&handle.to_le_bytes());
    b[4] = interest;
    b[8..16].copy_from_slice(&token.to_le_bytes());
    b[16..20].copy_from_slice(&waiter.to_le_bytes());
    b
}

/// The doorbells delivered to threads: (thread, seq, entries).
fn rung() -> Vec<(u32, u64, Vec<Ready>)> {
    take_sent()
        .into_iter()
        .map(|s| {
            let h = decode_header(&s.bytes).expect("a doorbell a client accepts");
            assert_eq!(h.port, 4460);
            (s.pid, h.seq, (0..h.count).map(|i| entry(&s.bytes, &h, i).unwrap()).collect())
        })
        .collect()
}

fn arm_as(tid: u32, seq: u64) -> Vec<Ready> {
    let mut out = [0u8; 4096];
    let n = serve::arm(tid, &seq.to_le_bytes(), &mut out).unwrap();
    let h = decode_header(&out[..n]).unwrap();
    assert_eq!(h.seq, 0);
    (0..h.count).map(|i| entry(&out[..n], &h, i).unwrap()).collect()
}
