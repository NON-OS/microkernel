// NONOS Operating System (AGPL-3.0-or-later)
//! The DHCP server of the router: one address, given to whoever asks (RFC 2131).

use smoltcp::wire::{DhcpMessageType, DhcpPacket, DhcpRepr, EthernetAddress, Ipv4Address};

use crate::router::{Router, Udp, ADDRESS};

pub const LEASED: Ipv4Address = Ipv4Address::new(10, 77, 0, 50);
const LEASE_SECS: u32 = 3600;

impl Router {
    pub(crate) fn dhcp(&mut self, from: EthernetAddress, payload: &[u8]) {
        let packet = DhcpPacket::new_checked(payload).expect("a whole DHCP message");
        let asked = DhcpRepr::parse(&packet).expect("a DHCP message");
        assert_eq!(asked.client_hardware_address, from, "it asks for its own station");
        let message_type = match asked.message_type {
            DhcpMessageType::Discover => {
                self.discovers += 1;
                DhcpMessageType::Offer
            }
            DhcpMessageType::Request => {
                self.acks += 1;
                DhcpMessageType::Ack
            }
            _ => return,
        };
        let given = DhcpRepr {
            message_type,
            your_ip: LEASED,
            server_ip: ADDRESS,
            router: Some(ADDRESS),
            subnet_mask: Some(Ipv4Address::new(255, 255, 255, 0)),
            requested_ip: None,
            client_identifier: None,
            server_identifier: Some(ADDRESS),
            parameter_request_list: None,
            dns_servers: Some(core::iter::once(ADDRESS).collect()),
            max_size: None,
            lease_duration: Some(LEASE_SECS),
            ..asked
        };
        let mut body = vec![0; given.buffer_len()];
        given.emit(&mut DhcpPacket::new_unchecked(&mut body)).expect("room for the message");
        self.udp(from, Ipv4Address::BROADCAST, Udp { ports: (67, 68), payload: &body });
    }
}
