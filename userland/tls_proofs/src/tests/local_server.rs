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

//! The real client against a local `openssl s_server -www` over TCP, on
//! demand only: `NONOS_TLS_SERVER=127.0.0.1:4433 cargo test --release
//! --features local-server local_server -- --nocapture`. Run once for each
//! suite the server is limited to with `-ciphersuites`: the handshake, the
//! client Finished the server checks, one request and its answer. The
//! curl-shaped hello is sent, or Tor's link one with NONOS_TLS_LINK=1.

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::session::{Io, SessionError};

struct Tcp(TcpStream);

impl Io for Tcp {
    fn write_all(&mut self, data: &[u8]) -> Result<(), SessionError> {
        self.0.write_all(data).map_err(|_| SessionError::Io)
    }
    fn read(&mut self, into: &mut [u8]) -> Result<usize, SessionError> {
        match self.0.read(into) {
            Ok(0) => Err(SessionError::Io),
            Ok(n) => Ok(n),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => Ok(0),
            Err(_) => Err(SessionError::Io),
        }
    }
}

#[test]
fn local_server_answers_a_request_over_the_suite_it_chose() {
    let addr = std::env::var("NONOS_TLS_SERVER").expect("ip:port of an openssl s_server -www");
    let tcp = TcpStream::connect(addr).expect("tcp");
    tcp.set_read_timeout(Some(Duration::from_millis(200))).expect("timeout");
    let mut io = Tcp(tcp);
    // NONOS_TLS_LINK=1 sends Tor's link hello; otherwise the curl-shaped one.
    let mut stream = if std::env::var("NONOS_TLS_LINK").is_ok() {
        crate::stream::connect_unauthenticated(&mut io, b"localhost").expect("handshake")
    } else {
        crate::stream::open(&mut io, b"localhost", None, None, false).expect("handshake")
    };
    stream.write_all(&mut io, b"GET / HTTP/1.0\r\n\r\n").expect("request");
    let (mut got, start) = (Vec::new(), Instant::now());
    while !got.windows(4).any(|w| w == b"\r\n\r\n") && start.elapsed() < Duration::from_secs(5) {
        match stream.read(&mut io) {
            Ok(part) => got.extend_from_slice(&part),
            Err(e) => panic!("read: {e:?} after {:?}", String::from_utf8_lossy(&got)),
        }
    }
    let text = String::from_utf8_lossy(&got);
    println!("{}", text.lines().next().unwrap_or(""));
    assert!(text.starts_with("HTTP/1.0 200"), "{text}");
}
