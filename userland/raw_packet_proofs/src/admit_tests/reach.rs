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
//! Where a packet may go, and what it may carry.

use nonos_raw_packet::admit::{admit, lab_host, Lab, Refusal};
use nonos_raw_packet::icmp;

use super::{lab, HOST, ME};
use crate::build::{icmp as icmp_pkt, set, syn};

#[test]
fn only_hosts_on_lab_networks_are_reached() {
    let nets = lab();
    let l = Lab { addr: ME, nets: &nets };
    for dst in [
        [10, 0, 2, 2],    // the uplink's gateway
        [8, 8, 8, 8],     // the internet
        [10, 77, 1, 9],   // outside the /24
        [10, 77, 0, 0],   // the network address
        [10, 77, 0, 255], // its broadcast
        [255, 255, 255, 255],
        [224, 0, 0, 1],
        [127, 0, 0, 1],
        ME,                // the card itself
        [192, 168, 50, 4], // the /30's network
        [192, 168, 50, 7], // and broadcast
    ] {
        assert_eq!(admit(&syn(ME, dst, 80), &l), Err(Refusal::Destination), "{dst:?}");
        assert!(!lab_host(dst, &l));
    }
    let none = Lab { addr: ME, nets: &[] };
    assert_eq!(admit(&syn(ME, HOST, 80), &none), Err(Refusal::Destination), "no lab, nowhere");
}

#[test]
fn other_protocols_and_icmp_error_reports_are_refused() {
    let nets = lab();
    let l = Lab { addr: ME, nets: &nets };
    let mut gre = syn(ME, HOST, 80);
    set(&mut gre, 9, 47);
    assert_eq!(admit(&gre, &l), Err(Refusal::Protocol));
    for kind in [icmp::DEST_UNREACHABLE, icmp::TIME_EXCEEDED, 4, 5, 12] {
        assert_eq!(admit(&icmp_pkt(ME, HOST, kind), &l), Err(Refusal::Protocol), "type {kind}");
    }
    for kind in [icmp::ECHO_REQUEST, 13, 17] {
        assert!(admit(&icmp_pkt(ME, HOST, kind), &l).is_ok(), "type {kind}");
    }
}
