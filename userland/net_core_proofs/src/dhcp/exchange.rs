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

//! A DHCP exchange as net.core runs it: its client, built by
//! iface/dhcp/create.rs, on an Ethernet link where the server is played by
//! a closure that answers each message the client sends with any replies it
//! likes. What an offer and an ack must be before net.core takes a lease,
//! held by the tests and by the `net_dhcp_reply` fuzz target.

use std::collections::VecDeque;

use smoltcp::iface::{Config, Interface, SocketSet};
use smoltcp::phy::{ChecksumCapabilities, Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::socket::dhcpv4::{Event, Socket as DhcpSocket};
use smoltcp::time::Instant;
use smoltcp::wire::{
    DhcpPacket, EthernetAddress, EthernetFrame, EthernetProtocol, IpProtocol, Ipv4Packet, UdpPacket,
};

use super::create::create;

/// The per-boot address of the card.
pub const MAC: [u8; 6] = [0x4a, 0x4f, 0xb4, 0x97, 0x46, 0xde];
const SERVER_MAC: [u8; 6] = [0x52, 0x55, 0x0a, 0x00, 0x02, 0x02];
/// The server, also the router it names.
pub const SERVER: [u8; 4] = [10, 0, 2, 2];
/// The address an honest server leases.
pub const LEASED: [u8; 4] = [10, 0, 2, 15];
/// The DNS server it names.
pub const DNS: [u8; 4] = [10, 0, 2, 3];
const SECONDS: i64 = 60;

pub const DISCOVER: u8 = 1;
pub const OFFER: u8 = 2;
pub const REQUEST: u8 = 3;
pub const ACK: u8 = 5;
pub const NAK: u8 = 6;

/// A message the client sent: its transaction id, message type and the
/// whole DHCP message.
pub struct Sent {
    pub xid: [u8; 4],
    pub kind: u8,
    pub dhcp: Vec<u8>,
}

/// The lease the client took.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lease {
    pub address: [u8; 4],
    pub prefix: u8,
    pub router: Option<[u8; 4]>,
    pub dns: Option<[u8; 4]>,
}

/// What an honest server sends in reply to `sent`: an OFFER of `LEASED`
/// to a DISCOVER, an ACK of it to a REQUEST.
pub fn honest(sent: &Sent) -> Vec<Vec<u8>> {
    match sent.kind {
        DISCOVER => vec![reply(sent.xid, OFFER, LEASED)],
        REQUEST => vec![reply(sent.xid, ACK, LEASED)],
        _ => vec![],
    }
}

/// A server's message of type `kind` for transaction `xid`, giving `yiaddr`
/// a /24 for an hour with the server as router and `DNS` as resolver.
pub fn reply(xid: [u8; 4], kind: u8, yiaddr: [u8; 4]) -> Vec<u8> {
    let mut m = vec![2, 1, 6, 0];
    m.extend_from_slice(&xid);
    m.extend_from_slice(&[0; 8]);
    m.extend_from_slice(&yiaddr);
    m.extend_from_slice(&SERVER);
    m.extend_from_slice(&[0; 4]);
    m.extend_from_slice(&MAC);
    m.resize(236, 0);
    m.extend_from_slice(&[99, 130, 83, 99, 53, 1, kind, 54, 4]);
    m.extend_from_slice(&SERVER);
    m.extend_from_slice(&[51, 4, 0, 0, 0x0e, 0x10, 1, 4, 255, 255, 255, 0, 3, 4]);
    m.extend_from_slice(&SERVER);
    m.extend_from_slice(&[6, 4]);
    m.extend_from_slice(&DNS);
    m.push(255);
    m
}

type Server<'a> = dyn FnMut(&Sent) -> Vec<Vec<u8>> + 'a;

struct Wire<'a> {
    now: i64,
    server: &'a mut Server<'a>,
    inbound: VecDeque<Vec<u8>>,
    sent: usize,
}

impl Wire<'_> {
    fn sent(&mut self, frame: &[u8]) {
        let Some(dhcp) = dhcp_of(frame) else { return };
        let Ok(p) = DhcpPacket::new_checked(&dhcp[..]) else { return };
        let kind = p.options().find(|o| o.kind == 53).and_then(|o| o.data.first().copied());
        let sent = Sent { xid: p.transaction_id().to_be_bytes(), kind: kind.unwrap_or(0), dhcp };
        self.sent += 1;
        for message in (self.server)(&sent) {
            self.inbound.push_back(frame_of(&message));
        }
    }
}

/// The DHCP message a frame carries from port 68 to port 67, if any.
fn dhcp_of(frame: &[u8]) -> Option<Vec<u8>> {
    let eth = EthernetFrame::new_checked(frame).ok()?;
    if eth.ethertype() != EthernetProtocol::Ipv4 {
        return None;
    }
    let ip = Ipv4Packet::new_checked(eth.payload()).ok()?;
    if ip.next_header() != IpProtocol::Udp {
        return None;
    }
    let udp = UdpPacket::new_checked(ip.payload()).ok()?;
    ((udp.src_port(), udp.dst_port()) == (68, 67)).then(|| udp.payload().to_vec())
}

/// `message` from the server's port 67, broadcast to port 68.
fn frame_of(message: &[u8]) -> Vec<u8> {
    let udp_len = 8 + message.len();
    let total = 20 + udp_len;
    let mut f = vec![0xFF; 6];
    f.extend_from_slice(&SERVER_MAC);
    f.extend_from_slice(&[0x08, 0x00]);
    f.extend_from_slice(&[0x45, 0, (total >> 8) as u8, total as u8, 0, 0, 0, 0, 64, 17, 0, 0]);
    f.extend_from_slice(&SERVER);
    f.extend_from_slice(&[255; 4]);
    f.extend_from_slice(&[0, 67, 0, 68]);
    f.extend_from_slice(&(udp_len as u16).to_be_bytes());
    f.extend_from_slice(&[0, 0]);
    f.extend_from_slice(message);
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
        caps.medium = Medium::Ethernet;
        caps.max_transmission_unit = 65_535;
        caps.checksum = ChecksumCapabilities::ignored();
        caps
    }

    fn receive(&mut self, _now: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        let frame = self.inbound.pop_front()?;
        Some((Rx(frame), Tx(self)))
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

/// How an exchange ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ended {
    /// The lease taken, if any, within a minute.
    pub lease: Option<Lease>,
    /// DHCP messages the client sent.
    pub sent: usize,
}

/// Run net.core's client for a minute, the server answering each message
/// with what `server` returns, until it takes a lease.
pub fn exchange(mut server: impl FnMut(&Sent) -> Vec<Vec<u8>>) -> Ended {
    let server: &mut Server<'_> = &mut server;
    let mut wire = Wire { now: 0, server, inbound: VecDeque::new(), sent: 0 };
    let mut config = Config::new(EthernetAddress(MAC).into());
    config.random_seed = 0x5eed_5eed_5eed_5eed;
    let mut iface = Interface::new(config, &mut wire, Instant::from_secs(0));
    let mut sockets = SocketSet::new(vec![]);
    let handle = create(&mut sockets);
    while wire.now < SECONDS * 1000 {
        iface.poll(Instant::from_millis(wire.now), &mut wire, &mut sockets);
        if let Some(Event::Configured(c)) = sockets.get_mut::<DhcpSocket>(handle).poll() {
            let lease = Lease {
                address: c.address.address().octets(),
                prefix: c.address.prefix_len(),
                router: c.router.map(|r| r.octets()),
                dns: c.dns_servers.first().map(|d| d.octets()),
            };
            return Ended { lease: Some(lease), sent: wire.sent };
        }
        wire.now += 100;
    }
    Ended { lease: None, sent: wire.sent }
}
