// NONOS Operating System (AGPL-3.0-or-later)
//! The router at the far end of the cable: it answers ARP for itself, gives
//! leases (router_dhcp.rs) and sends back what comes to its echo port.

use std::collections::VecDeque;

use smoltcp::phy::ChecksumCapabilities;
use smoltcp::wire::{ArpOperation, ArpPacket, ArpRepr, EthernetAddress, EthernetFrame};
use smoltcp::wire::{EthernetProtocol, EthernetRepr, IpProtocol, Ipv4Address, Ipv4Packet};
use smoltcp::wire::{Ipv4Repr, UdpPacket, UdpRepr};

pub const MAC: EthernetAddress = EthernetAddress([0x02, 0, 0, 0, 0, 0xFE]);
pub const ADDRESS: Ipv4Address = Ipv4Address::new(10, 77, 0, 1);
pub const ECHO: u16 = 7;

#[derive(Default)]
pub struct Router {
    /// Frames on their way to the adapter.
    pub waiting: VecDeque<Vec<u8>>,
    /// The station every frame came from, each once.
    pub stations: Vec<EthernetAddress>,
    pub discovers: u32,
    pub acks: u32,
    pub echoed: u32,
}

pub struct Udp<'a> {
    pub ports: (u16, u16),
    pub payload: &'a [u8],
}

impl Router {
    /// A frame that came over the wire.
    pub fn take(&mut self, frame: &[u8]) {
        let eth = EthernetFrame::new_checked(frame).expect("a whole frame");
        let from = eth.src_addr();
        if !self.stations.contains(&from) {
            self.stations.push(from);
        }
        match eth.ethertype() {
            EthernetProtocol::Arp => self.arp(from, eth.payload()),
            EthernetProtocol::Ipv4 => self.ipv4(from, eth.payload()),
            _ => {}
        }
    }

    fn arp(&mut self, from: EthernetAddress, payload: &[u8]) {
        let packet = ArpPacket::new_checked(payload).expect("a whole ARP packet");
        let Ok(ArpRepr::EthernetIpv4 {
            operation, source_protocol_addr, target_protocol_addr, ..
        }) = ArpRepr::parse(&packet)
        else {
            return;
        };
        if operation != ArpOperation::Request || target_protocol_addr != ADDRESS {
            return;
        }
        let answer = ArpRepr::EthernetIpv4 {
            operation: ArpOperation::Reply,
            source_hardware_addr: MAC,
            source_protocol_addr: ADDRESS,
            target_hardware_addr: from,
            target_protocol_addr: source_protocol_addr,
        };
        let mut body = vec![0; answer.buffer_len()];
        answer.emit(&mut ArpPacket::new_unchecked(&mut body));
        self.send(from, EthernetProtocol::Arp, &body);
    }

    fn ipv4(&mut self, from: EthernetAddress, payload: &[u8]) {
        let ip = Ipv4Packet::new_checked(payload).expect("a whole IPv4 packet");
        assert!(ip.verify_checksum());
        if ip.next_header() != IpProtocol::Udp {
            return;
        }
        let udp = UdpPacket::new_checked(ip.payload()).expect("a whole datagram");
        assert!(udp.verify_checksum(&ip.src_addr().into(), &ip.dst_addr().into()));
        match udp.dst_port() {
            67 => self.dhcp(from, udp.payload()),
            ECHO if ip.dst_addr() == ADDRESS => {
                self.echoed += 1;
                let back = Udp { ports: (ECHO, udp.src_port()), payload: udp.payload() };
                self.udp(from, ip.src_addr(), back);
            }
            _ => {}
        }
    }

    pub fn udp(&mut self, to: EthernetAddress, dst_addr: Ipv4Address, d: Udp<'_>) {
        let (udp, sums) =
            (UdpRepr { src_port: d.ports.0, dst_port: d.ports.1 }, ChecksumCapabilities::default());
        let (src_addr, payload_len) = (ADDRESS, udp.header_len() + d.payload.len());
        let next_header = IpProtocol::Udp;
        let ip = Ipv4Repr { src_addr, dst_addr, next_header, payload_len, hop_limit: 64 };
        let mut body = vec![0; ip.buffer_len() + payload_len];
        let mut packet = Ipv4Packet::new_unchecked(&mut body);
        ip.emit(&mut packet, &sums);
        let mut datagram = UdpPacket::new_unchecked(packet.payload_mut());
        let fill = |out: &mut [u8]| out.copy_from_slice(d.payload);
        let (src, dst) = (src_addr.into(), dst_addr.into());
        udp.emit(&mut datagram, &src, &dst, d.payload.len(), fill, &sums);
        self.send(to, EthernetProtocol::Ipv4, &body);
    }

    /// Queue a frame, padded to the 60 bytes a wire carries at least.
    fn send(&mut self, dst_addr: EthernetAddress, ethertype: EthernetProtocol, body: &[u8]) {
        let mut out = vec![0; (14 + body.len()).max(60)];
        let mut frame = EthernetFrame::new_unchecked(&mut out);
        EthernetRepr { src_addr: MAC, dst_addr, ethertype }.emit(&mut frame);
        frame.payload_mut()[..body.len()].copy_from_slice(body);
        self.waiting.push_back(out);
    }
}
