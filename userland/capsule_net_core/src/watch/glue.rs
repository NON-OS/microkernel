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
//! The one hop this stack runs, and where its levels come from: the
//! connection, listener and port tables, read under the interface lock.
//!
//! Lock order is the interface (state::with_iface), then the hop, then the
//! handle tables; nothing here takes the interface while holding the hop.

use nonos_libc::mk_ipc_send_to_pid;
use smoltcp::iface::SocketSet;
use smoltcp::socket::{tcp, udp};
use spin::Mutex;

use super::doorbell::{ENTRY, HEADER};
use super::engine::Hop;
use super::key::Watched;
use super::table::{Refused, HUP, READ};
use crate::handles::{self, MAX_SOCKETS};
use crate::listeners::{self, MAX_LISTENERS};
use crate::server::handlers::tcp::poll_bits::poll_bits;
use crate::server::handlers::udp::poll_bits::udp_poll_bits;
use crate::state;
use crate::udp_ports::{self, MAX_UDP_SOCKETS};

/// One watch for every object this stack can hold, so a watch on an
/// object that exists is never refused for room.
pub const CAP: usize = MAX_SOCKETS + MAX_LISTENERS + MAX_UDP_SOCKETS;

/// The port doorbells name: those of net.tcp, which serves both kinds' ARM.
const PORT: u32 = crate::register::PORT_TCP;

static HOP: Mutex<Hop<CAP>> = Mutex::new(Hop::new());

/// `key` level now, or None when its owner holds no such object.
fn level(sockets: &SocketSet<'static>, key: Watched) -> Option<u8> {
    match key {
        Watched::Conn { owner, index } => handles::get(index, owner).map(|h| {
            let s = sockets.get::<tcp::Socket>(h);
            poll_bits(s.state(), s.can_recv(), s.can_send())
        }),
        Watched::Listener { owner, index } => {
            listeners::readable(sockets, index, owner).map(|r| if r { READ } else { 0 })
        }
        Watched::Udp { owner, port } => {
            udp_ports::get(owner, port).map(|h| udp_poll_bits(sockets.get::<udp::Socket>(h)))
        }
    }
}

/// WATCH from `waiter`, the caller itself. Err(None) when the caller holds
/// no such object (or there is no interface to hold one on).
pub fn watch(key: Watched, interest: u8, token: u64, waiter: u32) -> Result<u8, Option<Refused>> {
    let now = state::with_iface(|_iface, sockets, _dev| level(sockets, key)).flatten();
    let now = now.ok_or(None)?;
    HOP.lock().watch(key, interest, token, waiter, now).map_err(Some)
}

/// UNWATCH, a close, or a new object taking `key` handle.
pub fn unwatch(key: Watched) {
    HOP.lock().unwatch(key);
}

/// ARM from `tid`: the length of the reply in `buf`.
pub fn arm(tid: u32, seq: u64, buf: &mut [u8]) -> usize {
    HOP.lock().arm(tid, seq, PORT, buf)
}

/// The watches of every owner `alive` says has ended.
pub fn forget_ended(alive: impl Fn(u32) -> bool) {
    HOP.lock().forget(|k| !alive(k.owner()));
}

/// Read every watched level and ring whoever a rise made due. An object
/// that is gone (the stack was rebuilt under it) reads as HUP, told once.
pub fn sweep() {
    if HOP.lock().idle() {
        return;
    }
    let mut buf = [0u8; HEADER + CAP * ENTRY];
    state::with_iface(|_iface, sockets, _dev| {
        HOP.lock().sweep(
            |key| level(sockets, key).unwrap_or(HUP),
            PORT,
            &mut buf,
            |tid, msg| mk_ipc_send_to_pid(tid, msg.as_ptr(), msg.len()) >= 0,
        );
    });
}
