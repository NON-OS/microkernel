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

//! A host reached by name through std, whatever network the person chose.
//! On Direct the name is resolved by net.dns and the stream goes straight
//! to the host. Off Direct, net.dns refuses the lookup (NOT_DIRECT), std
//! gives the name an address of its own in 240.0.0.0/8, and the connect goes
//! to net.sockets by name, which carries it through net.anon or net.socks5
//! so the exit resolves it (abi/services.toml [sockets.route]). The check
//! says which path it took and the status line of the server. A lookup or a
//! connect that fails is a SKIP, as a network that is not up is (an
//! isolated lane, or Tor and Nym not yet connected); a stream that opens
//! and then answers with anything but HTTP is a FAIL.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

const HOST: &str = "example.com";

/// What a tunnel may take to open (nonos_route_link OPEN_MS) and a reply to come.
const WAIT: Duration = Duration::from_secs(50);

/// Ok or Err for the report; None after a SKIP line it printed itself.
pub fn run() -> Option<Result<String, String>> {
    let addr = match (HOST, 80).to_socket_addrs().map(|mut a| a.find(SocketAddr::is_ipv4)) {
        Ok(Some(a)) => a,
        Ok(None) => return skip("the lookup gave no IPv4 address"),
        Err(e) => return skip(&format!("the lookup failed: {e}")),
    };
    let way = match addr {
        SocketAddr::V4(v4) if v4.ip().octets()[0] == 240 => "by name through Tor or Nym",
        _ => "directly, by its address",
    };
    let mut s = match TcpStream::connect_timeout(&addr, WAIT) {
        Ok(s) => s,
        Err(e) => return skip(&format!("{way}: the connect failed: {e}")),
    };
    Some(head(&mut s).map(|status| format!("{HOST} {way}: {status}")))
}

/// A HEAD request and the status line it brings back.
fn head(s: &mut TcpStream) -> Result<String, String> {
    s.set_read_timeout(Some(WAIT)).map_err(|e| format!("read timeout: {e}"))?;
    let ask = format!("HEAD / HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\n\r\n");
    s.write_all(ask.as_bytes()).map_err(|e| format!("write: {e}"))?;
    let mut got = Vec::new();
    let mut buf = [0u8; 512];
    while !got.windows(2).any(|w| w == b"\r\n") && got.len() < 4096 {
        match s.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => got.extend_from_slice(&buf[..n]),
            Err(e) => return Err(format!("read after {} bytes: {e}", got.len())),
        }
    }
    let line = got.split(|&b| b == b'\r').next().unwrap_or_default();
    let line = String::from_utf8_lossy(line).into_owned();
    if line.starts_with("HTTP/1.") {
        Ok(line)
    } else {
        Err(format!("not an HTTP answer: {line:?}"))
    }
}

fn skip(why: &str) -> Option<Result<String, String>> {
    println!("NONOS spawn proof SKIP connect by name: {why}");
    None
}
