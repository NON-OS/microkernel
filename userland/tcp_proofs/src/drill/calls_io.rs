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
//! The calls that move data or wait on the peer: accept, connect, write and
//! read. connect opens the connection and sends its SYN as net.tcp
//! handler does (handlers/connect/open.rs, mounted), without the handler
//! wait: the later segments of the script complete the handshake, as for a
//! connect that does not block. A write is sent in requests of at most one
//! the payload of the segment. A call that would wait for the peer says it blocks.

use std::collections::BTreeMap;

use super::calls::{fd_of, handle_of, num, Done, Fd};
use crate::peer::{handle_body, request, PEER_PORT, REMOTE};
use crate::protocol::{E_OK, E_RX_EMPTY, OP_ACCEPT, OP_RECV, OP_SEND, SEGMENT_PAYLOAD_MAX};

pub fn make(fds: &mut BTreeMap<i64, Fd>, name: &str, args: &str, ret: &str, fd: Option<Fd>, ended: &dyn Fn(u32) -> bool) -> Done {
    let want = num(ret);
    let na = |why: &str| Done::NotApplicable(format!("{name}: {why}"));
    let count = |dflt| args.split(',').nth(2).and_then(|n| n.trim().parse::<usize>().ok()).unwrap_or(dflt);
    match name {
        "accept" => {
            let Some(Fd::Listener(l)) = fd else { return na("accept on what is not a listener") };
            let (errno, b) = request(OP_ACCEPT, &l.to_le_bytes());
            match (errno, want) {
                (E_OK, Some(n)) if n >= 0 => {
                    fds.insert(n, Fd::Conn(handle_of(&b)));
                    Done::Ok
                }
                (e, Some(-1)) if e != E_OK => Done::Ok,
                (E_RX_EMPTY, _) => Done::Blocks,
                (e, _) => Done::Fail(format!("accept gave errno {e}, the script {ret}")),
            }
        }
        "connect" if ret.starts_with('0') || ret.contains("EINPROGRESS") => {
            let Some((h, tcb)) = super::open::connection(crate::peer::APP, REMOTE, PEER_PORT) else {
                return Done::Fail("connect found no room for a connection".into());
            };
            if crate::server::tcp_tx::send(tcb, crate::tcp::FLAG_SYN, &[]).is_err() {
                return Done::Fail("the SYN was not sent".into());
            }
            fd_of(args).map(|f| fds.insert(f, Fd::Conn(h)));
            Done::Ok
        }
        "connect" => na(&format!("a connect that fails at once ({ret})")),
        "write" | "send" => {
            let Some(Fd::Conn(h)) = fd else { return na("a write on what is not a connection") };
            let n = count(0);
            for chunk in (0..n).step_by(SEGMENT_PAYLOAD_MAX) {
                let mut body = handle_body(h);
                body.resize(4 + SEGMENT_PAYLOAD_MAX.min(n - chunk), 0);
                let errno = request(OP_SEND, &body).0;
                if errno != E_OK {
                    return if want == Some(-1) { Done::Ok } else { Done::Fail(format!("write of {n} gave errno {errno} at byte {chunk}, the script {ret}")) };
                }
            }
            if want == Some(n as i64) { Done::Ok } else { Done::Fail(format!("write of {n} went, the script {ret}")) }
        }
        _ => {
            let Some(Fd::Conn(h)) = fd else { return na("a read on what is not a connection") };
            let mut body = handle_body(h);
            body.extend_from_slice(&(count(65535) as u32).to_le_bytes());
            let (errno, data) = request(OP_RECV, &body);
            let got = match errno {
                E_OK => data.len() as i64,
                E_RX_EMPTY if ended(h) => 0,
                E_RX_EMPTY if want.is_some_and(|w| w > 0) => return Done::Blocks,
                _ => -1,
            };
            if Some(got) == want { Done::Ok } else { Done::Fail(format!("read gave {got} (errno {errno}), the script {ret}")) }
        }
    }
}
