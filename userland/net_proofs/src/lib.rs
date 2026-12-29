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

//! Host-runnable proofs for the network capsules' untrusted-input parsers. Each
//! `#[path]` include pulls the real capsule source, so the tests run production
//! parsing code against adversarial packets rather than a copy of it.

extern crate alloc;

// The real DNS module, addressed as `crate::dns` by its own source. The style
// lints are the choices of the real code, allowed on the include rather than
// restyled here.
#[allow(clippy::new_without_default, clippy::unnecessary_map_or)]
#[path = "../../capsule_net_dns/src/dns/mod.rs"]
pub mod dns;

// Minimal mirrors so the ICMP, ARP, TCP and DHCP parsers resolve their siblings.
pub mod arp;
pub mod dhcp;
pub mod ethernet;
pub mod icmp;
pub mod ipv4;
pub mod state;
pub mod tcp;

// The Ethernet of the DHCP client, IPv4 and UDP framing, from capsule source:
// it reads replies off net.l2 directly, before any address exists.
#[path = "../../capsule_net_dhcp/src/frame/mod.rs"]
pub mod frame;

// net.udp datagram builder and parser, from capsule source.
#[path = "../../capsule_net_udp/src/udp/mod.rs"]
pub mod udp;

// net.udp bind table, and the inbound type it holds, from capsule source.
pub mod ip_client;
pub mod udp_binds;

// net.core tables of its clients' connections and ports, from capsule source.
pub mod core_tables;

// Who may change the lease of net.dhcp, from capsule source.
#[path = "../../capsule_net_dhcp/src/server/lease_admin.rs"]
pub mod lease_admin;

// The NTP client request and reply checks, from capsule source.
#[path = "../../capsule_net_ntp/src/sntp.rs"]
pub mod sntp;
// The transmit timestamp of an NTP request, from capsule source.
#[path = "../../capsule_net_ntp/src/nonce.rs"]
pub mod ntp_nonce;
#[cfg(test)]
mod ntp_nonce_tests;
// The offset of the clock from HTTP Date answers, with no clear NTP.
pub use nonos_htp_time as htp;
// The clock from signed Roughtime answers through the tunnel.
pub use nonos_roughtime as roughtime;
#[cfg(test)]
mod htp_date_tests;
#[cfg(test)]
mod htp_tests;
#[cfg(test)]
mod ipv4_build_tests;
#[cfg(test)]
mod ipv4_parse_tests;
#[cfg(test)]
mod ipv4_source_tests;

#[cfg(test)]
mod arp_learn_random_tests;
#[cfg(test)]
mod arp_learn_tests;
#[cfg(test)]
mod arp_tests;
#[cfg(test)]
mod core_port_share_tests;
#[cfg(test)]
mod core_table_end_tests;
#[cfg(test)]
mod core_table_tests;
#[cfg(test)]
mod dhcp_frame_tests;
#[cfg(test)]
mod dhcp_option_rules_tests;
#[cfg(test)]
mod dhcp_request_tests;
#[cfg(test)]
mod dhcp_tests;
#[cfg(test)]
mod dns_answer_tests;
#[cfg(test)]
mod dns_query_tests;
#[cfg(test)]
mod dns_tests;
#[cfg(test)]
mod icmp_tests;
#[cfg(test)]
mod lease_admin_tests;
#[cfg(test)]
mod roughtime_message_tests;
#[cfg(test)]
mod roughtime_quorum_tests;
#[cfg(test)]
mod roughtime_server;
#[cfg(test)]
mod roughtime_verify_tests;
#[cfg(test)]
mod sntp_tests;
#[cfg(test)]
mod tcp_rfc;
#[cfg(test)]
mod tcp_tests;
#[cfg(test)]
mod udp_bind_tests;
#[cfg(test)]
mod udp_tests;
// The SDK file client's reply checks, mounted by path.
pub mod sdk_fs_reply;
