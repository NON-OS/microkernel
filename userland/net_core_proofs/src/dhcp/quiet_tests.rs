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

//! What net.core sends with nobody asking for anything: its stack built as
//! iface/build.rs builds it, with its DHCP socket and, as after a lease, a
//! DNS socket, polled for ten minutes on a link that keeps every frame and
//! answers none. Only the DHCP client may speak: no lookup, no time server,
//! no check for updates, nothing to any host.

use smoltcp::iface::{Config, Interface, SocketSet};
use smoltcp::time::Instant;
use smoltcp::wire::{
    EthernetAddress, EthernetFrame, EthernetProtocol, IpProtocol, Ipv4Packet, UdpPacket,
};

use super::create::create;
use super::device::Wire;
use super::install_dns_socket::install_dns_socket;

const MAC: [u8; 6] = [0x4a, 0x4f, 0xb4, 0x97, 0x46, 0xde];
const MINUTES: i64 = 10;

/// Every frame the stack sent in `MINUTES`, polled every 100 ms as the
/// serve loop does when idle, with a DNS socket for `dns` if any.
pub(super) fn quiet_boot(dns: Option<[u8; 4]>) -> Vec<Vec<u8>> {
    let mut wire = Wire::default();
    let mut config = Config::new(EthernetAddress(MAC).into());
    config.random_seed = 0x5eed_5eed_5eed_5eed;
    let mut iface = Interface::new(config, &mut wire, Instant::from_secs(0));
    let mut sockets = SocketSet::new(vec![]);
    create(&mut sockets);
    if let Some(ip) = dns {
        assert!(install_dns_socket(&mut sockets, ip).is_some());
    }
    for ms in (0..MINUTES * 60_000).step_by(100) {
        iface.poll(Instant::from_millis(ms), &mut wire, &mut sockets);
    }
    wire.0
}

/// Whether a frame is the DHCP client's: UDP from port 68 to port 67.
pub(super) fn dhcp(frame: &[u8]) -> bool {
    let Ok(eth) = EthernetFrame::new_checked(frame) else { return false };
    if eth.ethertype() != EthernetProtocol::Ipv4 {
        return false;
    }
    let Ok(ip) = Ipv4Packet::new_checked(eth.payload()) else { return false };
    if ip.next_header() != IpProtocol::Udp {
        return false;
    }
    let Ok(udp) = UdpPacket::new_checked(ip.payload()) else { return false };
    (udp.src_port(), udp.dst_port()) == (68, 67)
}

#[test]
fn nothing_but_dhcp_leaves_when_nobody_asks() {
    for dns in [None, Some([10, 0, 2, 3])] {
        let frames = quiet_boot(dns);
        let other: Vec<_> = frames.iter().filter(|f| !dhcp(f)).collect();
        println!("{dns:?}: {} frames in {MINUTES} min, {} not DHCP", frames.len(), other.len());
        assert!(!frames.is_empty(), "the DHCP client asks for a lease");
        assert!(other.is_empty(), "{} frames that are not DHCP", other.len());
    }
}

#[test]
fn an_unanswered_dhcp_client_asks_at_most_once_every_ten_seconds() {
    let frames = quiet_boot(None);
    assert!(frames.len() as i64 <= MINUTES * 6 + 1, "{} discovers in {MINUTES} min", frames.len());
}

/* The count sees what an ask sends: a lookup started is one more frame that
 * is not DHCP. */
#[test]
fn a_lookup_someone_asked_for_is_counted() {
    use smoltcp::socket::dns::Socket as DnsSocket;
    use smoltcp::wire::{DnsQueryType, IpCidr, Ipv4Address};
    let mut wire = Wire::default();
    let mut iface =
        Interface::new(Config::new(EthernetAddress(MAC).into()), &mut wire, Instant::from_secs(0));
    iface.update_ip_addrs(|a| {
        let _ = a.push(IpCidr::new(Ipv4Address::new(10, 0, 2, 15).into(), 24));
    });
    let _ = iface.routes_mut().add_default_ipv4_route(Ipv4Address::new(10, 0, 2, 2));
    let mut sockets = SocketSet::new(vec![]);
    let dns = install_dns_socket(&mut sockets, [10, 0, 2, 3]).expect("a server");
    let s = sockets.get_mut::<DnsSocket>(dns);
    s.start_query(iface.context(), "example.com", DnsQueryType::A).expect("started");
    for ms in (0..2_000).step_by(100) {
        iface.poll(Instant::from_millis(ms), &mut wire, &mut sockets);
    }
    assert!(wire.0.iter().any(|f| !dhcp(f)), "the lookup's frames are counted");
}
