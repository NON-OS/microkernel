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

use nonos_libc::mk_thread_group;
use spin::Mutex;

use super::body;
use super::fan::Fan;
use super::table::Refused;
use crate::protocol::{E_BAD_LEN, E_BAD_WAITER, E_NO_HANDLE, E_TABLE_FULL};
use crate::sockets::{Socket, SocketKey, SOCKETS, TABLE_CAP};

#[path = "serve_below.rs"]
mod below;
use below::{below, unwatch_below};

#[path = "serve_bell.rs"]
mod bell;
pub use bell::{from_core, owed, settle, tell};

/// The port of this service (Capsule.mk), which its doorbells name.
pub(super) const PORT: u32 = 4460;

pub(super) static FAN: Mutex<Fan<TABLE_CAP>> = Mutex::new(Fan::new());
/// The seq of a net.core doorbell whose ARM failed, to send again.
pub(super) static CORE_ARM: Mutex<Option<u64>> = Mutex::new(None);

fn group_of(pid: u32) -> Option<u32> {
    u32::try_from(mk_thread_group(pid)).ok()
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
