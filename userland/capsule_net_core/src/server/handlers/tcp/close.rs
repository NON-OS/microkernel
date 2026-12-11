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

//! net.tcp CLOSE and SHUTDOWN; `release` aborts a connection with unread bytes
//! (RFC 2525 2.17), else closes it, and leaves the socket to the stack to drop.

use smoltcp::iface::{SocketHandle, SocketSet};
use smoltcp::socket::tcp;

use crate::handles;
use crate::listeners;
use crate::protocol::tcp::{E_BAD_LEN, E_NO_SOCKET, E_OK, MAGIC_NTCP, OP_CLOSE, OP_SHUTDOWN};
use crate::server::parse_req::Request;
use crate::server::respond::reply;
use crate::state;

pub fn handle(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if body.len() < 4 {
        let _ = reply(sender_pid, MAGIC_NTCP, OP_CLOSE, E_BAD_LEN, req.request_id, &[], tx);
        return;
    }
    let app_handle = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);

    if listeners::is_listener(app_handle) {
        return close_listener(sender_pid, req, app_handle, tx);
    }

    let sock_handle = match handles::get(app_handle, sender_pid) {
        Some(h) => h,
        None => {
            let _ = reply(sender_pid, MAGIC_NTCP, OP_CLOSE, E_NO_SOCKET, req.request_id, &[], tx);
            return;
        }
    };

    state::with_iface(|_iface, sockets, _dev| release(sockets, sock_handle));
    handles::free(app_handle, sender_pid);
    crate::watch::unwatch(crate::watch::key::Watched::Conn {
        owner: sender_pid,
        index: app_handle,
    });

    let _ = reply(sender_pid, MAGIC_NTCP, OP_CLOSE, E_OK, req.request_id, &[], tx);
}

/// SHUTDOWN: send FIN after what was written and keep the connection, which
/// smoltcp close is: it goes on receiving until the peer finishes. A
/// listener has nothing to finish sending.
pub fn shutdown(sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let errno = match body.get(..4) {
        None => E_BAD_LEN,
        Some(b) => {
            let app_handle = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
            match handles::get(app_handle, sender_pid) {
                Some(h) if !listeners::is_listener(app_handle) => {
                    state::with_iface(|_iface, sockets, _dev| {
                        sockets.get_mut::<tcp::Socket>(h).close();
                    });
                    E_OK
                }
                _ => E_NO_SOCKET,
            }
        }
    };
    let _ = reply(sender_pid, MAGIC_NTCP, OP_SHUTDOWN, errno, req.request_id, &[], tx);
}

/// A listener socket and every connection it queued go as a client
/// close lets go of a connection.
fn close_listener(sender_pid: u32, req: &Request, handle: u32, tx: &mut [u8]) {
    let closed = state::with_iface(|_iface, sockets, _dev| {
        let taken = listeners::close(handle, sender_pid)?;
        for sock_handle in taken {
            release(sockets, sock_handle);
        }
        Some(())
    });
    let errno = if closed.flatten().is_some() { E_OK } else { E_NO_SOCKET };
    let _ = reply(sender_pid, MAGIC_NTCP, OP_CLOSE, errno, req.request_id, &[], tx);
}

/// Let go of a connection as its client close does, leaving the stack to
/// finish the exchange with the peer and drop the socket after.
pub fn release(sockets: &mut SocketSet<'static>, sock_handle: SocketHandle) {
    let sock = sockets.get_mut::<tcp::Socket>(sock_handle);
    /* Bytes the application never read cannot be delivered now, and a
     * graceful close would advertise a full buffer to the peer forever;
     * TCP resets such a connection instead (RFC 2525, section 2.17). */
    if sock.recv_queue() > 0 {
        sock.abort();
    } else {
        sock.close();
    }
    state::adopt(sock_handle);
}
