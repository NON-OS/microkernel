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

//! Loopback listeners and the connections waiting on them. A stream socket
//! of a capsule other than nsh.front listens for loopback alone: net.tcp is
//! never asked, so only a socket on this machine reaches it. A connect to
//! 127.0.0.0/8 pairs at once with a fresh socket of the process of the listener,
//! held in its backlog until ACCEPT hands it over.

extern crate alloc;

use alloc::vec::Vec;

use spin::Mutex;

use super::rules::{BACKLOG_MAX, LISTENERS_PER_PROCESS, READABLE, STREAMS_PER_PROCESS};
use super::stream;
use crate::protocol::{E_ALREADY_BOUND, E_CONN_REFUSED, E_NO_TRANSPORT, E_TABLE_FULL};
use crate::sockets::{Kind, RemoteAddr4, SocketKey, SOCKETS};

/// (listener, its end of a connection not yet accepted).
static BACKLOG: Mutex<Vec<(SocketKey, SocketKey)>> = Mutex::new(Vec::new());

/// Make `key` a loopback listener, unless its process holds its share.
pub fn listen(key: SocketKey) -> Result<(), u16> {
    let pid = key.pid;
    if SOCKETS.count(|s| s.key.pid == pid && s.listening && s.looped) >= LISTENERS_PER_PROCESS {
        return Err(E_TABLE_FULL);
    }
    SOCKETS
        .with(key, |s| {
            s.listening = true;
            s.looped = true;
            s.tunnel_level = 0;
        })
        .ok_or(E_NO_TRANSPORT)
}

/// Connect `client` to the loopback listener on `port`.
pub fn connect(client: SocketKey, port: u16) -> Result<(), u16> {
    let busy =
        |s: &crate::sockets::Socket| s.looped || s.listening || s.tunnel || s.transport_handle != 0;
    if SOCKETS.with(client, |s| busy(s)).unwrap_or(true) {
        return Err(E_ALREADY_BOUND);
    }
    let listener = SOCKETS
        .first(|s| s.listening && s.looped && s.local.is_some_and(|l| l.port == port))
        .ok_or(E_CONN_REFUSED)?;
    let lkey = listener.key;
    if BACKLOG.lock().iter().filter(|(l, _)| *l == lkey).count() >= BACKLOG_MAX {
        return Err(E_CONN_REFUSED);
    }
    if [client.pid, lkey.pid].iter().any(|&p| stream::held_by(p) >= STREAMS_PER_PROCESS) {
        return Err(E_TABLE_FULL);
    }
    let server = SOCKETS.open(lkey.pid, Kind::Stream).ok_or(E_TABLE_FULL)?;
    let from = SOCKETS.with(client, |s| s.local).flatten().map_or(0, |l| l.port);
    SOCKETS.with(server, |s| {
        s.bound = true;
        s.looped = true;
        s.local = listener.local;
        s.remote = Some(RemoteAddr4 { ip: [127, 0, 0, 1], port: from });
    });
    let joined = SOCKETS.with(client, |s| {
        s.bound = true;
        s.looped = true;
        s.remote = Some(RemoteAddr4 { ip: [127, 0, 0, 1], port });
    });
    if joined.is_none() {
        SOCKETS.close(server);
        return Err(E_NO_TRANSPORT);
    }
    stream::pair(client, server);
    BACKLOG.lock().push((lkey, server));
    ready(lkey);
    Ok(())
}

/// The next connection waiting on `listener`, now its process to use;
/// no transport while none waits, as an empty ACCEPT is answered.
pub fn accept(listener: SocketKey) -> Result<SocketKey, u16> {
    let taken = {
        let mut b = BACKLOG.lock();
        let i = b.iter().position(|(l, _)| *l == listener).ok_or(E_NO_TRANSPORT)?;
        b.remove(i).1
    };
    ready(listener);
    Ok(taken)
}

/// A listener closing: every connection still waiting on it is closed,
/// which its client reads as the end of its stream.
pub fn close_listener(listener: SocketKey) {
    let waiting: Vec<SocketKey> = {
        let mut b = BACKLOG.lock();
        let w = b.iter().filter(|(l, _)| *l == listener).map(|(_, s)| *s).collect();
        b.retain(|(l, _)| *l != listener);
        w
    };
    for s in waiting {
        stream::close(s);
        SOCKETS.close(s);
    }
}

/// A listener is readable while a connection waits for its ACCEPT.
fn ready(listener: SocketKey) {
    let waits = BACKLOG.lock().iter().any(|(l, _)| *l == listener);
    let bits = if waits { READABLE } else { 0 };
    let _ = SOCKETS.with(listener, |s| s.tunnel_level = bits);
    crate::watch::tell(listener, bits);
}
