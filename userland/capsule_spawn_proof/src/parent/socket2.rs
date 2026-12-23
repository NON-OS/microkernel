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

//! UDP datagrams through socket2.

use crate::datagram_refusal::{bound, sent, Checked};

/// The UDP echo on the host through socket2, as tokio and other crates reach
/// sockets. The socket says it is DGRAM; recv_from returns the payload as
/// sent, without the six-byte sender the service puts ahead of it, and names
/// the echo; and a read timeout set on the socket holds, on the socket
/// itself rather than on a borrowed std socket, so a read never waits
/// forever. Off Direct the bind, or send_to, is refused at once, by design,
/// and the check says SKIP (datagram_refusal.rs).
pub(super) fn socket2_datagrams() -> Result<Checked, String> {
    use socket2::{Domain, Protocol, SockAddr, Socket, Type};
    use std::mem::MaybeUninit;
    use std::time::{Duration, Instant};
    let echo: std::net::SocketAddr = "10.0.2.2:4591".parse().expect("address");
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
        .map_err(|e| format!("new: {e:?}"))?;
    if s.r#type().map_err(|e| format!("{e:?}"))? != Type::DGRAM {
        return Err("type() is not DGRAM".into());
    }
    let any: std::net::SocketAddr = "0.0.0.0:0".parse().expect("address");
    if let Err(found) = bound(|| s.bind(&SockAddr::from(any))) {
        return found;
    }
    s.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| format!("{e:?}"))?;
    if let Err(found) = sent(echo, || s.send_to(b"socket2-nonos", &SockAddr::from(echo))) {
        return found;
    }
    let mut buf = [MaybeUninit::<u8>::uninit(); 64];
    let (n, from) = s.recv_from(&mut buf).map_err(|e| format!("recv_from: {e:?}"))?;
    // SAFETY: recv_from wrote the first n bytes.
    let got: Vec<u8> = buf[..n].iter().map(|b| unsafe { b.assume_init() }).collect();
    if got != b"socket2-nonos" {
        return Err(format!("echo came back as {got:?}"));
    }
    if from.as_socket() != Some(echo) {
        return Err(format!("recv_from named {:?}, not {echo}", from.as_socket()));
    }
    s.set_read_timeout(Some(Duration::from_millis(300))).map_err(|e| format!("{e:?}"))?;
    if s.read_timeout().map_err(|e| format!("{e:?}"))? != Some(Duration::from_millis(300)) {
        return Err("read_timeout() is not what was set".into());
    }
    let start = Instant::now();
    match s.recv(&mut buf) {
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) => {}
        other => return Err(format!("a read with nothing sent gave {other:?}")),
    }
    let waited = start.elapsed();
    if waited > Duration::from_secs(5) {
        return Err(format!("the 300 ms timeout took {waited:?}"));
    }
    Ok(Checked::Pass(format!(
        "DGRAM; payload whole from {echo}; an idle read timed out after {} ms",
        waited.as_millis()
    )))
}
