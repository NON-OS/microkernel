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

//! `receive`: one request from the service inbox with a wait that shortens while
//! traffic flows; records the kernel request id a held reply answers by.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use nonos_libc::ipc::{ipc_recv_req, IpcReqMeta};

use super::cadence::{next_wait, note_idle, note_work};

const SERVICE_INBOX: u64 = 0;

/// Ticks of quiet left before the loop goes back to waiting patiently.
static BUSY: AtomicU32 = AtomicU32::new(0);
/// The id of the kernel for the request received last, 0 when none is owed a
/// reply: what a lookup held past its turn answers by (MkIpcReplyTo).
static REQUEST: AtomicU64 = AtomicU64::new(0);

/// The id of the request received last (MkIpcRecvReq meta).
pub fn request() -> u64 {
    REQUEST.load(Ordering::Relaxed)
}

/// Wait for a request, for as long as the connection can afford.
///
/// The wait is also how long an arriving packet sits in the card before
/// anything looks at it, because the device is polled when this returns. A
/// fixed fifty milliseconds is cheap while nothing is happening and very
/// expensive during a handshake, which is several round trips that each pay
/// it once. So the loop waits briefly while there is traffic and settles
/// back down when there is none.
/// Whether the loop is in an active exchange rather than sitting quiet.
///
/// Exposed so the serve loop can poll the device at the rate of the exchange while
/// one is in flight, and fall back to a floor when there is nothing to carry.
pub fn attentive() -> bool {
    BUSY.load(Ordering::Relaxed) > 0
}

/// One request, waited for as `next_wait` says; `bound` when a link is
/// bound.
pub fn receive(rx: &mut [u8], sender_pid: &mut u32, bound: bool) -> i64 {
    let wait = next_wait(&BUSY, bound);
    let mut meta = IpcReqMeta::default();
    let n = ipc_recv_req(SERVICE_INBOX, &mut rx[..], wait, &mut meta);
    *sender_pid = meta.sender;
    REQUEST.store(if n > 0 { meta.request } else { 0 }, Ordering::Relaxed);
    if n > 0 {
        note_work(&BUSY);
    } else {
        note_idle(&BUSY);
    }
    n
}
