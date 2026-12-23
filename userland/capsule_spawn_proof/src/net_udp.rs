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

//! UDP through std on NONOS: timeouts, nonblocking reads and options, and
//! datagrams to and from the host echo.

use crate::datagram_refusal::{bound, sent, Checked};

/// A UDP receive honours its timeout and nonblocking mode, and each option
/// either does what the stack does or says Unsupported. Off Direct the bind
/// is refused at once, by design, and the check says SKIP
/// (datagram_refusal.rs).
pub fn udp_options() -> Result<Checked, String> {
    use std::io::ErrorKind::{TimedOut, Unsupported, WouldBlock};
    let sock = match bound(|| std::net::UdpSocket::bind("0.0.0.0:4600")) {
        Ok(sock) => sock,
        Err(found) => return found,
    };
    let mut buf = [0u8; 64];
    sock.set_read_timeout(Some(std::time::Duration::from_millis(300)))
        .map_err(|e| format!("{e:?}"))?;
    let began = std::time::Instant::now();
    match sock.recv(&mut buf) {
        Err(e) if e.kind() == TimedOut || e.kind() == WouldBlock => {}
        other => return Err(format!("recv with a timeout and nothing sent gave {other:?}")),
    }
    let waited = began.elapsed();
    if waited < std::time::Duration::from_millis(250) {
        return Err(format!("the 300 ms timeout lapsed after {waited:?}"));
    }
    sock.set_nonblocking(true).map_err(|e| format!("{e:?}"))?;
    match sock.recv(&mut buf) {
        Err(e) if e.kind() == WouldBlock => {}
        other => return Err(format!("a nonblocking recv gave {other:?}, not WouldBlock")),
    }
    sock.set_ttl(64).map_err(|e| format!("set_ttl(64): {e:?}"))?;
    for (what, r) in [
        ("set_ttl(32)", sock.set_ttl(32)),
        ("set_broadcast(true)", sock.set_broadcast(true)),
        ("set_multicast_ttl_v4", sock.set_multicast_ttl_v4(4)),
    ] {
        match r {
            Err(e) if e.kind() == Unsupported => {}
            other => return Err(format!("{what} gave {other:?}, not Unsupported")),
        }
    }
    Ok(Checked::Pass(format!(
        "timeout waited {waited:?}; nonblocking WouldBlock; ttl 64 kept, others Unsupported"
    )))
}

/// Datagrams to the UDP echo on the host (10.0.2.2:4591 under QEMU) and back. The
/// payload must come back as sent, without the six bytes of source address
/// the UDP service puts ahead of it, and recv_from must name the echo as its
/// sender. A datagram longer than the buffer is cut, and none of it is left
/// for the next read. A connected socket sends and receives without
/// addresses; an unconnected one refuses send. Off Direct the bind, or the
/// first send_to, is refused at once, by design, and the check says SKIP
/// (datagram_refusal.rs).
pub fn udp_datagrams() -> Result<Checked, String> {
    use std::io::ErrorKind::{NotConnected, TimedOut, WouldBlock};
    use std::net::{SocketAddr, UdpSocket};
    let echo: SocketAddr = "10.0.2.2:4591".parse().expect("address");
    let s = match bound(|| UdpSocket::bind("0.0.0.0:0")) {
        Ok(s) => s,
        Err(found) => return found,
    };
    s.set_read_timeout(Some(std::time::Duration::from_secs(5))).map_err(|e| format!("{e:?}"))?;
    match s.send(b"nowhere") {
        Err(e) if e.kind() == NotConnected => {}
        other => return Err(format!("send unconnected: {other:?}, not NotConnected")),
    }
    if let Err(found) = sent(echo, || s.send_to(b"hello-nonos", echo)) {
        return found;
    }
    let mut buf = [0u8; 64];
    let (n, from) = s.recv_from(&mut buf).map_err(|e| format!("recv_from: {e:?}"))?;
    if &buf[..n] != b"hello-nonos" {
        return Err(format!("echo came back as {:?}", &buf[..n]));
    }
    if from != echo {
        return Err(format!("recv_from named {from}, not {echo}"));
    }
    let long: Vec<u8> = (0..100u8).collect();
    s.send_to(&long, echo).map_err(|e| format!("send_to 100: {e:?}"))?;
    let mut small = [0u8; 10];
    let (n, _) = s.recv_from(&mut small).map_err(|e| format!("recv_from 10: {e:?}"))?;
    if n != 10 || small[..] != long[..10] {
        return Err(format!("a 100-byte datagram into 10 bytes gave {n}: {small:?}"));
    }
    s.set_read_timeout(Some(std::time::Duration::from_millis(500)))
        .map_err(|e| format!("{e:?}"))?;
    match s.recv_from(&mut buf) {
        Err(e) if e.kind() == TimedOut || e.kind() == WouldBlock => {}
        other => return Err(format!("the rest of the cut datagram came back: {other:?}")),
    }
    s.set_read_timeout(Some(std::time::Duration::from_secs(5))).map_err(|e| format!("{e:?}"))?;
    s.connect(echo).map_err(|e| format!("connect: {e:?}"))?;
    s.send(b"connected").map_err(|e| format!("send connected: {e:?}"))?;
    let n = s.recv(&mut buf).map_err(|e| format!("recv connected: {e:?}"))?;
    if &buf[..n] != b"connected" {
        return Err(format!("connected echo came back as {:?}", &buf[..n]));
    }
    Ok(Checked::Pass(format!("payload whole and from {echo}; 100 bytes cut to 10 with nothing left over; connected send and recv; unconnected send refused")))
}
