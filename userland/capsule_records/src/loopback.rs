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

//! The loopback figures: one TCP connection from the probe to itself on
//! 127.0.0.1, which net.sockets pairs inside the service
//! (capsule_net_sockets/src/loopback), 64 MiB through it and then 10 000
//! one-byte round trips on it.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use crate::io::{self, Clock};
use crate::reader::Reader;
use crate::sock::{self, SEND_MAX};
use crate::stats::{MIB, US};

const LOCAL: [u8; 4] = [127, 0, 0, 1];
/// The port of the listener; the next ones are tried when another holds it.
const FIRST_PORT: u16 = 47_000;
const TOTAL: u64 = 64 * MIB;
/// Bytes sent before the other end drains them: about half of what one
/// loopback end holds unread (STREAM_IN_MAX, 64 KiB). A send past that waits
/// for a read, which a probe on one thread would never make.
const WINDOW: usize = 32 * 1024;
const TRIPS: usize = 10_000;

/// A listener and both ends of the one connection it accepted.
struct Pair {
    svc: u32,
    listener: u32,
    client: u32,
    server: u32,
}

impl Drop for Pair {
    fn drop(&mut self) {
        for h in [self.client, self.server, self.listener] {
            sock::close(self.svc, h);
        }
    }
}

fn pair(svc: u32) -> Result<Pair, u16> {
    let listener = sock::stream(svc)?;
    let mut p = Pair { svc, listener, client: 0, server: 0 };
    let port = (FIRST_PORT..FIRST_PORT + 16)
        .find(|&port| sock::bind(svc, listener, LOCAL, port).is_ok())
        .ok_or(sock::NO_REPLY)?;
    sock::listen(svc, listener)?;
    p.client = sock::stream(svc)?;
    sock::connect(svc, p.client, LOCAL, port)?;
    p.server = sock::accept(svc, listener)?;
    Ok(p)
}

pub fn run(svc: u32, clock: Clock) {
    let p = match pair(svc) {
        Ok(p) => p,
        Err(e) => {
            let why = format!("no loopback connection, net.sockets status {e}");
            io::skipped("loopback_tcp_throughput", &why);
            return io::skipped("loopback_tcp_rtt", &why);
        }
    };
    throughput(&p, clock);
    rtt(&p, clock);
}

fn throughput(p: &Pair, clock: Clock) {
    let data = vec![0x5Au8; SEND_MAX];
    let mut drain = Reader::new(p.svc, p.server);
    let (t0, mut moved) = (clock.now(), 0u64);
    while moved < TOTAL {
        let mut sent = 0;
        while sent < WINDOW {
            match sock::send(p.svc, p.client, &data) {
                Ok(n) => sent += n,
                Err(e) => return stalled("loopback_tcp_throughput", "send", e),
            }
        }
        match drain.read_exact(sent) {
            Ok(n) if n == sent => moved += n as u64,
            Ok(_) => return stalled("loopback_tcp_throughput", "read", 0),
            Err(e) => return stalled("loopback_tcp_throughput", "read", e),
        }
    }
    io::rate("loopback_tcp_throughput", clock, moved, clock.now() - t0);
}

fn rtt(p: &Pair, clock: Clock) {
    let (mut at_client, mut at_server) =
        (Reader::new(p.svc, p.client), Reader::new(p.svc, p.server));
    let mut samples: Vec<u64> = Vec::with_capacity(TRIPS);
    for _ in 0..TRIPS {
        let t0 = clock.now();
        let trip = sock::send(p.svc, p.client, &[1])
            .and_then(|_| at_server.read_exact(1))
            .and_then(|_| sock::send(p.svc, p.server, &[1]))
            .and_then(|_| at_client.read_exact(1));
        if let Err(e) = trip {
            return stalled("loopback_tcp_rtt", "round trip", e);
        }
        samples.push(clock.now() - t0);
    }
    io::spread("loopback_tcp_rtt", "us", US, clock, &mut samples);
}

fn stalled(name: &str, what: &str, status: u16) {
    io::skipped(name, &format!("{what} failed, net.sockets status {status}"));
}
