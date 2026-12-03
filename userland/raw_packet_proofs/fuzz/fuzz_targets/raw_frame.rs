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
//! Any frame off the lab card: the Ethernet, ARP, IPv4 and ICMP readers
//! never panic and never read past the bytes given, and an ARP packet they
//! accept writes back to exactly the bytes read.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_raw_packet::{arp, ether, icmp, ipv4};

fuzz_target!(|data: &[u8]| {
    let Ok(e) = ether::parse(data) else { return };
    assert!(e.payload_at <= data.len());
    let body = &data[e.payload_at..];
    match e.ethertype {
        ether::ARP => {
            if let Ok(a) = arp::parse(body) {
                let mut again = [0u8; arp::LEN];
                arp::write(&mut again, &a).unwrap();
                assert_eq!(&again[..], &body[..arp::LEN]);
            }
        }
        ether::IPV4 => {
            if let Ok(h) = ipv4::parse(body) {
                assert!(h.header_len <= h.total_len && h.total_len <= body.len());
                if h.proto == ipv4::PROTO_ICMP {
                    if let Ok(m) = icmp::parse(h.payload(body)) {
                        if icmp::is_error(m.kind) {
                            let _ = icmp::quoted(h.payload(body));
                        }
                    }
                }
            }
        }
        _ => {}
    }
});
