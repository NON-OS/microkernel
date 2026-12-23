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

//! Lookups through smoltcp's DNS socket over a lossy link 500 ms each way,
//! timed on the host, asking as net.core does and as it did before.

use std::collections::VecDeque;

use smoltcp::iface::{Config, Interface, SocketHandle, SocketSet};
use smoltcp::phy::{ChecksumCapabilities, Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::socket::dns::Socket as DnsSocket;
use smoltcp::time::Instant;
use smoltcp::wire::{HardwareAddress, IpAddress, IpCidr, Ipv4Address};

use super::asks::{due, Asks};
use super::verdict::Found;

const LOCAL: [u8; 4] = [10, 0, 2, 15];
const SERVER: [u8; 4] = [10, 0, 2, 3];
const ANSWER: [u8; 4] = [192, 0, 2, 80];
const ONE_WAY_MS: i64 = 500;
/// net.core's TIMEOUT_MS: how long a caller waits for its lookup.
const DEADLINE_MS: i64 = 3000;
/// How often the serve loop polls while a lookup waits.
const POLL_MS: i64 = 10;
const LOOKUPS: usize = 400;

/// A link to one resolver: each query is lost, or its reply is, `loss` in
/// a hundred, and a reply arrives a round trip after its query left.
struct Wire {
    now: i64,
    loss: u64,
    seed: u64,
    inbound: VecDeque<(i64, Vec<u8>)>,
    /// Queries that reached the wire.
    queries: usize,
    /// Whether the resolver says the name does not exist.
    nxdomain: bool,
    /// Frames that left for anything but the server's port 53.
    elsewhere: usize,
}

impl Wire {
    fn lost(&mut self) -> bool {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed % 100 < self.loss
    }

    fn sent(&mut self, frame: &[u8]) {
        let ihl = usize::from(frame[0] & 0x0F) * 4;
        if frame[9] != 17 || frame[16..20] != SERVER || frame[ihl + 2..ihl + 4] != [0, 53] {
            self.elsewhere += 1;
            return;
        }
        self.queries += 1;
        let (query_lost, reply_lost) = (self.lost(), self.lost());
        if query_lost || reply_lost {
            return;
        }
        let sport = [frame[ihl], frame[ihl + 1]];
        let mut dns = frame[ihl + 8..].to_vec();
        dns[2] = 0x81;
        dns[3] = if self.nxdomain { 0x83 } else { 0x80 };
        if !self.nxdomain {
            dns[7] = 1;
            dns.extend_from_slice(&[0xC0, 0x0C, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
            dns.extend_from_slice(&ANSWER);
        }
        let udp_len = 8 + dns.len();
        let total = 20 + udp_len;
        let mut reply = vec![0x45, 0, (total >> 8) as u8, total as u8, 0, 0, 0, 0, 64, 17, 0, 0];
        reply.extend_from_slice(&SERVER);
        reply.extend_from_slice(&LOCAL);
        reply.extend_from_slice(&[
            0,
            53,
            sport[0],
            sport[1],
            (udp_len >> 8) as u8,
            udp_len as u8,
            0,
            0,
        ]);
        reply.extend_from_slice(&dns);
        self.inbound.push_back((self.now + 2 * ONE_WAY_MS, reply));
    }
}

impl Device for Wire {
    type RxToken<'a> = Rx;
    type TxToken<'a> = Tx<'a>;

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ip;
        caps.max_transmission_unit = 1500;
        caps.checksum = ChecksumCapabilities::ignored();
        caps
    }

    fn receive(&mut self, _now: Instant) -> Option<(Rx, Tx<'_>)> {
        match self.inbound.front() {
            Some(&(at, _)) if at <= self.now => {
                let (_, frame) = self.inbound.pop_front()?;
                Some((Rx(frame), Tx(self)))
            }
            _ => None,
        }
    }

    fn transmit(&mut self, _now: Instant) -> Option<Tx<'_>> {
        Some(Tx(self))
    }
}

struct Rx(Vec<u8>);

impl RxToken for Rx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

struct Tx<'a>(&'a mut Wire);

impl TxToken for Tx<'_> {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut frame = vec![0u8; len];
        let r = f(&mut frame);
        self.0.sent(&frame);
        r
    }
}

/// A wire, an interface on it and one DNS socket for the resolver.
fn link(loss: u64) -> (Wire, Interface, SocketSet<'static>, SocketHandle) {
    let mut wire = Wire {
        now: 0,
        loss,
        seed: 0x9E37_79B9_7F4A_7C15,
        inbound: VecDeque::new(),
        queries: 0,
        nxdomain: false,
        elsewhere: 0,
    };
    let mut iface =
        Interface::new(Config::new(HardwareAddress::Ip), &mut wire, Instant::from_millis(0));
    iface.update_ip_addrs(|a| {
        let _ = a.push(IpCidr::new(IpAddress::v4(10, 0, 2, 15), 24));
    });
    let mut sockets = SocketSet::new(vec![]);
    let server = IpAddress::Ipv4(Ipv4Address::from_octets(SERVER));
    let dns = sockets.add(DnsSocket::new(&[server], vec![]));
    (wire, iface, sockets, dns)
}

/// Answered lookups and the slowest answer, in ms, asking each server at
/// most `most` times.
fn run(loss: u64, most: usize) -> (usize, i64) {
    let (mut wire, mut iface, mut sockets, dns) = link(loss);
    let (mut answered, mut slowest) = (0, 0);
    for i in 0..LOOKUPS {
        let name = format!("h{i}.example.com");
        let t0 = wire.now;
        let mut asks = Asks::new();
        loop {
            let now = wire.now;
            if now - t0 > DEADLINE_MS {
                break;
            }
            asks.ask(&mut iface, sockets.get_mut::<DnsSocket>(dns), &name, due(t0, now).min(most));
            iface.poll(Instant::from_millis(now), &mut wire, &mut sockets);
            if let Found::Address(ip) = asks.read(sockets.get_mut::<DnsSocket>(dns)) {
                assert_eq!(ip, ANSWER);
                answered += 1;
                slowest = slowest.max(now - t0);
                break;
            }
            wire.now += POLL_MS;
        }
        asks.cancel(sockets.get_mut::<DnsSocket>(dns));
        // Replies to an ended lookup land before the next begins.
        wire.now += 2 * ONE_WAY_MS;
        iface.poll(Instant::from_millis(wire.now), &mut wire, &mut sockets);
    }
    (answered, slowest)
}

/*
 * net.core used to send each server one query and leave the resending to
 * smoltcp, whose second send goes a second after the first and its third two
 * after that: on this link only two sends could be answered inside the three
 * seconds a caller waits, and at 30% loss a quarter of lookups timed out.
 */
#[test]
fn lookups_over_a_lossy_link_500_ms_each_way() {
    for (loss, least) in [(0u64, LOOKUPS), (10, LOOKUPS - 4), (30, LOOKUPS * 9 / 10)] {
        let (before, _) = run(loss, 1);
        let (answered, slowest) = run(loss, usize::MAX);
        println!(
            "loss {loss:>2}%, 500 ms each way: {answered}/{LOOKUPS} answered, slowest {slowest} ms (one query each: {before}/{LOOKUPS})"
        );
        assert!(answered >= least, "{answered}/{LOOKUPS} answered at {loss}% loss");
    }
}

#[test]
fn a_server_is_asked_again_every_700_ms_three_times_at_most() {
    let at = [0, 699, 700, 1399, 1400, 2900, i64::MAX];
    assert_eq!(at.map(|ms| due(1_000, 1_000_i64.saturating_add(ms))), [1, 1, 2, 2, 3, 3, 3]);
    assert_eq!(due(1_000, 0), 1, "a clock behind the start");
}

/*
 * A server that answers that the name does not exist has said all it will:
 * the lookup fails as soon as that answer is in, not at the deadline as if
 * no one had answered, and the server is not asked again.
 */
#[test]
fn a_server_that_says_no_such_name_is_not_asked_again() {
    let (mut wire, mut iface, mut sockets, dns) = link(0);
    wire.nxdomain = true;
    let mut asks = Asks::new();
    let mut failed_at = None;
    while wire.now <= DEADLINE_MS {
        let now = wire.now;
        asks.ask(&mut iface, sockets.get_mut::<DnsSocket>(dns), "nothing.example", due(0, now));
        iface.poll(Instant::from_millis(now), &mut wire, &mut sockets);
        if asks.read(sockets.get_mut::<DnsSocket>(dns)) == Found::Failed && failed_at.is_none() {
            failed_at = Some(now);
        }
        wire.now += POLL_MS;
    }
    assert_eq!(failed_at, Some(2 * ONE_WAY_MS), "failed when the answer came");
    assert_eq!(wire.queries, 2, "the second ask went before the answer, none after");
}

/*
 * Every query of a lookup, the first and every one asked again, leaves for
 * the server the lease named and its port 53, and for nothing else.
 */
#[test]
fn every_query_goes_to_the_server_the_lease_named_and_nowhere_else() {
    let (mut wire, mut iface, mut sockets, dns) = link(30);
    for i in 0..50 {
        let name = format!("h{i}.example.com");
        let t0 = wire.now;
        let mut asks = Asks::new();
        while wire.now - t0 <= DEADLINE_MS {
            let now = wire.now;
            asks.ask(&mut iface, sockets.get_mut::<DnsSocket>(dns), &name, due(t0, now));
            iface.poll(Instant::from_millis(now), &mut wire, &mut sockets);
            if matches!(asks.read(sockets.get_mut::<DnsSocket>(dns)), Found::Address(_)) {
                break;
            }
            wire.now += POLL_MS;
        }
        asks.cancel(sockets.get_mut::<DnsSocket>(dns));
    }
    assert!(wire.queries > 50, "lookups were asked again: {}", wire.queries);
    assert_eq!(wire.elsewhere, 0);
}
