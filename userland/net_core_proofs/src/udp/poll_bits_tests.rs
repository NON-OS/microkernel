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

use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet};
use smoltcp::socket::udp::{PacketBuffer, PacketMetadata, Socket};
use smoltcp::time::{Duration, Instant};
use smoltcp::wire::{HardwareAddress, IpAddress, IpCidr, IpEndpoint};

use super::poll_bits::udp_poll_bits;
use crate::protocol::udp::{POLL_READABLE, POLL_WRITABLE};
use crate::tcp::link::Link;

const ADDR: IpAddress = IpAddress::v4(10, 0, 0, 1);

/// Two UDP sockets on one interface over the loopback link: `a` on 5000,
/// `b` on 6000, each with room for `slots` datagrams of 512 bytes.
struct Two {
    link: Link,
    iface: Interface,
    sockets: SocketSet<'static>,
    a: SocketHandle,
    b: SocketHandle,
    now: Instant,
}

fn socket(slots: usize, port: u16) -> Socket<'static> {
    let rx = PacketBuffer::new(vec![PacketMetadata::EMPTY; slots], vec![0; 512 * slots]);
    let tx = PacketBuffer::new(vec![PacketMetadata::EMPTY; slots], vec![0; 512 * slots]);
    let mut s = Socket::new(rx, tx);
    s.bind(port).unwrap();
    s
}

impl Two {
    fn new(slots: usize) -> Two {
        let mut link = Link::default();
        let mut iface = Interface::new(Config::new(HardwareAddress::Ip), &mut link, Instant::ZERO);
        iface.update_ip_addrs(|a| a.push(IpCidr::new(ADDR, 24)).unwrap());
        let mut sockets = SocketSet::new(vec![]);
        let a = sockets.add(socket(slots, 5000));
        let b = sockets.add(socket(slots, 6000));
        Two { link, iface, sockets, a, b, now: Instant::ZERO }
    }

    fn run(&mut self) {
        for _ in 0..5 {
            self.now += Duration::from_millis(10);
            self.iface.poll(self.now, &mut self.link, &mut self.sockets);
        }
    }

    fn bits(&self, h: SocketHandle) -> u8 {
        udp_poll_bits(self.sockets.get::<Socket>(h))
    }

    fn send_a_to_b(&mut self, payload: &[u8]) {
        let to = IpEndpoint::new(ADDR, 6000);
        self.sockets.get_mut::<Socket>(self.a).send_slice(payload, to).unwrap();
        self.run();
    }
}

#[test]
fn a_freshly_bound_socket_is_writable_and_not_readable() {
    let t = Two::new(4);
    assert_eq!(t.bits(t.b), POLL_WRITABLE);
}

#[test]
fn a_waiting_datagram_makes_the_socket_readable() {
    let mut t = Two::new(4);
    t.send_a_to_b(b"probe");
    assert_eq!(t.bits(t.b), POLL_READABLE | POLL_WRITABLE);
}

/// A reactor polls before it reads, and may poll many times: none of that
/// may take the datagram the read is waiting for.
#[test]
fn polling_never_takes_the_datagram() {
    let mut t = Two::new(4);
    t.send_a_to_b(b"probe");
    for _ in 0..16 {
        assert_eq!(t.bits(t.b) & POLL_READABLE, POLL_READABLE);
    }
    let mut buf = [0u8; 64];
    let (n, meta) = t.sockets.get_mut::<Socket>(t.b).recv_slice(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"probe");
    assert_eq!(meta.endpoint.port, 5000);
}

#[test]
fn reading_the_last_datagram_clears_readable() {
    let mut t = Two::new(4);
    t.send_a_to_b(b"one");
    t.send_a_to_b(b"two");
    let mut buf = [0u8; 64];
    let _ = t.sockets.get_mut::<Socket>(t.b).recv_slice(&mut buf).unwrap();
    assert_eq!(t.bits(t.b) & POLL_READABLE, POLL_READABLE, "one still queued");
    let _ = t.sockets.get_mut::<Socket>(t.b).recv_slice(&mut buf).unwrap();
    assert_eq!(t.bits(t.b), POLL_WRITABLE);
}

/// The boundary a sender meets: a transmit queue that is full until the
/// interface drains it. Writable must drop while it is full and return once
/// the interface has sent.
#[test]
fn a_full_transmit_queue_is_not_writable_until_it_drains() {
    let mut t = Two::new(1);
    let to = IpEndpoint::new(ADDR, 6000);
    t.sockets.get_mut::<Socket>(t.a).send_slice(b"fill", to).unwrap();
    assert_eq!(t.bits(t.a) & POLL_WRITABLE, 0, "one slot, one queued");
    t.run();
    assert_eq!(t.bits(t.a) & POLL_WRITABLE, POLL_WRITABLE);
}
