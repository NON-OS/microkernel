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
//! The socket of a script calls made through the requests of net.tcp: socket, bind
//! and the SO_REUSEADDR and O_NONBLOCK settings need no request of their
//! own; listen, accept, connect, write, read and close are those of the capsule.
//! A call or setting with no counterpart in net.tcp makes the script not
//! applicable. What a call returned is held to what the script says it
//! returns, in the terms of Linux: a byte count, 0 at the end of the stream, or
//! -1 and an error.

use std::collections::BTreeMap;
use std::string::String;

use crate::peer::{handle_body, request};
use crate::protocol::{E_OK, OP_CLOSE, OP_LISTEN};

/// The port the server of a script listens on (packetdrill default).
pub const PORT: u16 = 8080;

#[derive(Clone, Copy, Debug)]
pub enum Fd {
    Socket,
    Listener(u32),
    Conn(u32),
}

/// What a call came to: done as the script says, not as it says (a
/// failure), not done yet because it waits for segments to come (it blocks),
/// or a call the runner cannot make (not applicable).
pub enum Done {
    Ok,
    Fail(String),
    Blocks,
    NotApplicable(String),
}

pub fn num(ret: &str) -> Option<i64> {
    ret.split_whitespace().next()?.parse().ok()
}

pub fn handle_of(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

pub fn fd_of(args: &str) -> Option<i64> {
    args.split(',').next()?.trim().parse().ok()
}

/// Make call `name(args) = ret`, given the descriptors so far and whether
/// the FIN of the peer has arrived on a connection (`ended`).
pub fn make(fds: &mut BTreeMap<i64, Fd>, name: &str, args: &str, ret: &str, ended: &dyn Fn(u32) -> bool) -> Done {
    let want = num(ret);
    let fd = fd_of(args).and_then(|f| fds.get(&f).copied());
    let na = |why: &str| Done::NotApplicable(format!("{name}: {why}"));
    if ret.contains("EFAULT") {
        return na("a bad address, which a request carrying its bytes cannot have");
    }
    match name {
        "socket" if args.contains("SOCK_STREAM") => {
            want.map(|n| fds.insert(n, Fd::Socket));
            Done::Ok
        }
        "socket" => na("not a TCP socket"),
        "setsockopt" if args.contains("SO_REUSEADDR") => Done::Ok,
        "setsockopt" => na(&format!("the option {args} has no net.tcp setting")),
        "fcntl" if args.contains("O_NONBLOCK") && args.contains("F_SETFL") => Done::Ok,
        "bind" => Done::Ok,
        "listen" => {
            let (errno, b) = request(OP_LISTEN, &PORT.to_le_bytes());
            if let (E_OK, Some(f)) = (errno, fd_of(args)) {
                fds.insert(f, Fd::Listener(handle_of(&b)));
                return Done::Ok;
            }
            Done::Fail(format!("listen refused, errno {errno}"))
        }
        "accept" | "connect" | "write" | "send" | "read" | "recv" => super::calls_io::make(fds, name, args, ret, fd, ended),
        "close" => {
            if let Some(Fd::Conn(h) | Fd::Listener(h)) = fd {
                let _ = request(OP_CLOSE, &handle_body(h));
            }
            fd_of(args).map(|f| fds.remove(&f));
            Done::Ok
        }
        _ => na("no net.tcp counterpart"),
    }
}
