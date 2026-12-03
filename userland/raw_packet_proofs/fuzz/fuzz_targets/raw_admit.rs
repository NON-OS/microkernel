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
//! Any bytes a client could hand net.raw to send: the rule never panics,
//! and what it admits is from the lab card's address, to a host on a lab
//! network, whole, and TCP, UDP or a non-error ICMP message.

#![no_main]

use std::sync::atomic::{AtomicU64, Ordering};

use libfuzzer_sys::fuzz_target;
use nonos_raw_packet::admit::{admit, lab_host, Lab};
use nonos_raw_packet::cidr::Cidr;
use nonos_raw_packet::{icmp, ipv4};

mod raw_admit_repair;
use raw_admit_repair::repair;

static ADMITTED: AtomicU64 = AtomicU64::new(0);

const ME: [u8; 4] = [10, 77, 0, 2];

fuzz_target!(|data: &[u8]| {
    let nets = [Cidr::new([10, 77, 0, 0], 24).unwrap(), Cidr::new([192, 168, 50, 4], 30).unwrap()];
    let lab = Lab { addr: ME, nets: &nets };
    check(data, &lab);
    let mut fixed = data.to_vec();
    repair(&mut fixed);
    check(&fixed, &lab);
});

fn check(data: &[u8], lab: &Lab) {
    let nets = lab.nets;
    let Ok(a) = admit(data, lab) else { return };
    if ADMITTED.fetch_add(1, Ordering::Relaxed) == 0 {
        eprintln!("raw_admit: first packet admitted");
    }
    let h = ipv4::parse(data).expect("admitted, so it reads");
    assert_eq!(h.src, ME, "admitted a packet from another address");
    assert!(lab_host(h.dst, lab) && a.dst == h.dst, "admitted a packet to a non-lab host");
    assert!(nets.iter().any(|n| n.contains(h.dst)));
    assert_eq!(h.total_len, data.len());
    assert!(!h.fragment && h.ttl > 0);
    assert!(matches!(h.proto, ipv4::PROTO_TCP | ipv4::PROTO_UDP | ipv4::PROTO_ICMP));
    if h.proto == ipv4::PROTO_ICMP {
        assert!(!icmp::is_error(h.payload(data)[0]));
    }
}
