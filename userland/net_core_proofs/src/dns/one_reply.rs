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

//! One lookup as net.core asks it (`asks`), over smoltcp's DNS socket, with
//! the resolver played by a closure that answers each query it is sent with
//! any datagrams it likes: what a reply must be before net.core takes an
//! address from it, held by the tests and by the `net_dns_reply` fuzz target.

use std::collections::VecDeque;

use smoltcp::iface::{Config, Interface, SocketSet};
use smoltcp::phy::{ChecksumCapabilities, Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::socket::dns::Socket as DnsSocket;
use smoltcp::time::Instant;
use smoltcp::wire::{HardwareAddress, IpAddress, IpCidr, Ipv4Address};

use super::asks::{due, Asks};
use super::verdict::Found;

pub const LOCAL: [u8; 4] = [10, 0, 2, 15];
/// The one server the lease named.
pub const SERVER: [u8; 4] = [10, 0, 2, 3];
/// The address an honest server gives.
pub const ANSWER: [u8; 4] = [192, 0, 2, 80];
/// The name every lookup here asks for.
pub const NAME: &str = "host.example.com";
/// net.core's TIMEOUT_MS.
pub const DEADLINE_MS: i64 = 3000;
const POLL_MS: i64 = 10;
const ONE_WAY_MS: i64 = 20;

/// A query as it left for the server: the source port and the DNS message.
pub struct Query {
    pub sport: u16,
    pub dns: Vec<u8>,
}

impl Query {
    pub fn txid(&self) -> [u8; 2] {
        [self.dns[0], self.dns[1]]
    }
}

/// A datagram the resolver's side of the wire sends back.
pub struct Reply {
    pub src: [u8; 4],
    pub src_port: u16,
    pub dst_port: u16,
    pub dns: Vec<u8>,
}

impl Reply {
    /// From the server's port 53 to the port the query came from.
    pub fn from_server(q: &Query, dns: Vec<u8>) -> Self {
        Self { src: SERVER, src_port: 53, dst_port: q.sport, dns }
    }
}

/// The reply an honest server gives: the query's header and question back,
/// as a response, with one A record for the question's name.
pub fn honest(q: &Query) -> Vec<u8> {
    let mut dns = q.dns.clone();
    dns[2] = 0x81;
    dns[3] = 0x80;
    dns[7] = 1;
    dns.extend_from_slice(&[0xC0, 0x0C, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
    dns.extend_from_slice(&ANSWER);
    dns
}

/// A response with id `txid`, one question for `qname` of `qtype`, and
/// one A record `ip` owned by `owner` (`None`: the question's name).
pub fn response(
    txid: [u8; 2],
    qname: &str,
    qtype: u16,
    owner: Option<&str>,
    ip: [u8; 4],
) -> Vec<u8> {
    let mut dns = vec![txid[0], txid[1], 0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0];
    dns.extend_from_slice(&encode(qname));
    dns.extend_from_slice(&qtype.to_be_bytes());
    dns.extend_from_slice(&[0, 1]);
    match owner {
        Some(o) => dns.extend_from_slice(&encode(o)),
        None => dns.extend_from_slice(&[0xC0, 0x0C]),
    }
    dns.extend_from_slice(&[0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
    dns.extend_from_slice(&ip);
    dns
}

/// `name` as DNS labels.
pub fn encode(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for label in name.split('.') {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out
}

type Answer<'a> = dyn FnMut(&Query) -> Vec<Reply> + 'a;

struct Wire<'a> {
    now: i64,
    answer: &'a mut Answer<'a>,
    inbound: VecDeque<(i64, Vec<u8>)>,
    queries: usize,
    elsewhere: usize,
}

impl Wire<'_> {
    fn sent(&mut self, frame: &[u8]) {
        let ihl = usize::from(frame[0] & 0x0F) * 4;
        if frame[9] != 17 || frame[16..20] != SERVER || frame[ihl + 2..ihl + 4] != [0, 53] {
            self.elsewhere += 1;
            return;
        }
        self.queries += 1;
        let q = Query {
            sport: u16::from_be_bytes([frame[ihl], frame[ihl + 1]]),
            dns: frame[ihl + 8..].to_vec(),
        };
        for r in (self.answer)(&q) {
            self.inbound.push_back((self.now + 2 * ONE_WAY_MS, ip_frame(&r)));
        }
    }
}

fn ip_frame(r: &Reply) -> Vec<u8> {
    let udp_len = 8 + r.dns.len();
    let total = 20 + udp_len;
    let mut f = vec![0x45, 0, (total >> 8) as u8, total as u8, 0, 0, 0, 0, 64, 17, 0, 0];
    f.extend_from_slice(&r.src);
    f.extend_from_slice(&LOCAL);
    f.extend_from_slice(&r.src_port.to_be_bytes());
    f.extend_from_slice(&r.dst_port.to_be_bytes());
    f.extend_from_slice(&(udp_len as u16).to_be_bytes());
    f.extend_from_slice(&[0, 0]);
    f.extend_from_slice(&r.dns);
    f
}

impl<'a> Device for Wire<'a> {
    type RxToken<'b>
        = Rx
    where
        Self: 'b;
    type TxToken<'b>
        = Tx<'b, 'a>
    where
        Self: 'b;

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ip;
        caps.max_transmission_unit = 65_535;
        caps.checksum = ChecksumCapabilities::ignored();
        caps
    }

    fn receive(&mut self, _now: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        match self.inbound.front() {
            Some(&(at, _)) if at <= self.now => {
                let (_, frame) = self.inbound.pop_front()?;
                Some((Rx(frame), Tx(self)))
            }
            _ => None,
        }
    }

    fn transmit(&mut self, _now: Instant) -> Option<Self::TxToken<'_>> {
        Some(Tx(self))
    }
}

pub struct Rx(Vec<u8>);

impl RxToken for Rx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

pub struct Tx<'b, 'a>(&'b mut Wire<'a>);

impl TxToken for Tx<'_, '_> {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut frame = vec![0u8; len];
        let r = f(&mut frame);
        self.0.sent(&frame);
        r
    }
}

/// How one lookup ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ended {
    /// What it came to: still pending means it ran to its deadline.
    pub found: Found,
    /// Queries that left for the server's port 53.
    pub queries: usize,
    /// Frames that left for anywhere else.
    pub elsewhere: usize,
}

/// Look `NAME` up as net.core does, the server answering each query with
/// what `answer` returns, until an address or a failure is read or the
/// deadline passes.
pub fn lookup(answer: impl FnMut(&Query) -> Vec<Reply>) -> Ended {
    lookup_name(NAME, answer)
}

/// The same for `name`.
pub fn lookup_name(name: &str, mut answer: impl FnMut(&Query) -> Vec<Reply>) -> Ended {
    let answer: &mut Answer<'_> = &mut answer;
    let mut wire = Wire { now: 0, answer, inbound: VecDeque::new(), queries: 0, elsewhere: 0 };
    let mut iface =
        Interface::new(Config::new(HardwareAddress::Ip), &mut wire, Instant::from_millis(0));
    iface.update_ip_addrs(|a| {
        let _ = a.push(IpCidr::new(IpAddress::v4(10, 0, 2, 15), 24));
    });
    let mut sockets = SocketSet::new(vec![]);
    let server = IpAddress::Ipv4(Ipv4Address::from_octets(SERVER));
    let dns = sockets.add(DnsSocket::new(&[server], vec![]));
    let mut asks = Asks::new();
    let mut found = Found::Pending;
    while wire.now <= DEADLINE_MS {
        let now = wire.now;
        asks.ask(&mut iface, sockets.get_mut::<DnsSocket>(dns), name, due(0, now));
        iface.poll(Instant::from_millis(now), &mut wire, &mut sockets);
        found = asks.read(sockets.get_mut::<DnsSocket>(dns));
        if found != Found::Pending {
            break;
        }
        wire.now += POLL_MS;
    }
    asks.cancel(sockets.get_mut::<DnsSocket>(dns));
    Ended { found, queries: wire.queries, elsewhere: wire.elsewhere }
}
