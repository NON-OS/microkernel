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

//! One TCP connection over `Link`, both ends armed as net.core arms its
//! sockets, with a clock the proofs move by hand.

use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet};
use smoltcp::socket::tcp::{Socket, SocketBuffer, State};
use smoltcp::time::{Duration, Instant};
use smoltcp::wire::{HardwareAddress, IpAddress, IpCidr};

use super::link::Link;
use crate::tcp_liveness::arm;

pub struct Pair {
    pub link: Link,
    iface: Interface,
    pub sockets: SocketSet<'static>,
    pub client: SocketHandle,
    pub server: SocketHandle,
    now: Instant,
}

fn socket() -> Socket<'static> {
    sized(4096, 4096)
}

/// A socket with `rx` bytes to receive into and `tx` to send from, armed.
fn sized(rx: usize, tx: usize) -> Socket<'static> {
    let mut s = Socket::new(SocketBuffer::new(vec![0; rx]), SocketBuffer::new(vec![0; tx]));
    arm(&mut s);
    s
}

impl Pair {
    /// 10.0.0.1:40000 to 10.0.0.1:80, established.
    pub fn established() -> Pair {
        Pair::over(Link::default(), socket(), socket())
    }

    /// As `established`, over `link`, the client receiving into `rx` bytes as
    /// a connection net.core opens does, the server sending from `tx`.
    pub fn sized_over(link: Link, rx: usize, tx: usize) -> Pair {
        Pair::over(link, sized(rx, 16 * 1024), sized(64 * 1024, tx))
    }

    fn over(mut link: Link, mut client: Socket<'static>, mut server: Socket<'static>) -> Pair {
        let mut iface = Interface::new(Config::new(HardwareAddress::Ip), &mut link, Instant::ZERO);
        let addr = IpAddress::v4(10, 0, 0, 1);
        iface.update_ip_addrs(|a| a.push(IpCidr::new(addr, 24)).unwrap());
        let mut sockets = SocketSet::new(vec![]);
        server.listen(80).unwrap();
        let server = sockets.add(server);
        client.connect(iface.context(), (addr, 80), 40000).unwrap();
        let client = sockets.add(client);
        let mut p = Pair { link, iface, sockets, client, server, now: Instant::ZERO };
        p.run(Duration::from_secs(1));
        // A lost SYN or SYN-ACK is sent again within a few seconds.
        for _ in 0..10 {
            if p.state(client) == State::Established {
                break;
            }
            p.run(Duration::from_secs(1));
        }
        assert_eq!(p.state(client), State::Established);
        p
    }

    /// One poll, `step` after the last.
    pub fn step(&mut self, step: Duration) {
        self.now += step;
        self.iface.poll(self.now, &mut self.link, &mut self.sockets);
    }

    /// Poll every 100 ms for `span`, as the serve loop polls an idle stack.
    pub fn run(&mut self, span: Duration) {
        let end = self.now + span;
        while self.now < end {
            self.now += Duration::from_millis(100);
            self.iface.poll(self.now, &mut self.link, &mut self.sockets);
        }
    }

    pub fn state(&self, h: SocketHandle) -> State {
        self.sockets.get::<Socket>(h).state()
    }
}
