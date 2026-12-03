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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! The admission rule, one refusal at a time, each by changing one thing in
//! a packet that is otherwise admitted.

mod reach;
mod whole;

use nonos_raw_packet::admit::{admit, Admitted, Lab, Refusal};
use nonos_raw_packet::cidr::Cidr;
use nonos_raw_packet::icmp;
use nonos_raw_packet::ipv4::{PROTO_ICMP, PROTO_TCP, PROTO_UDP};

use crate::build::{icmp as icmp_pkt, syn, udp};

const ME: [u8; 4] = [10, 77, 0, 2];
const HOST: [u8; 4] = [10, 77, 0, 9];

fn lab() -> [Cidr; 2] {
    [Cidr::new([10, 77, 0, 0], 24).unwrap(), Cidr::new([192, 168, 50, 4], 30).unwrap()]
}

#[test]
fn a_syn_a_datagram_and_an_echo_from_the_card_to_a_lab_host_go() {
    let nets = lab();
    let l = Lab { addr: ME, nets: &nets };
    assert_eq!(admit(&syn(ME, HOST, 80), &l), Ok(Admitted { proto: PROTO_TCP, dst: HOST }));
    assert_eq!(admit(&udp(ME, HOST, 53, b"q"), &l), Ok(Admitted { proto: PROTO_UDP, dst: HOST }));
    assert_eq!(
        admit(&icmp_pkt(ME, [192, 168, 50, 5], icmp::ECHO_REQUEST), &l),
        Ok(Admitted { proto: PROTO_ICMP, dst: [192, 168, 50, 5] })
    );
}

#[test]
fn a_packet_from_any_other_address_is_refused() {
    let nets = lab();
    let l = Lab { addr: ME, nets: &nets };
    for src in [[10, 77, 0, 3], [10, 0, 2, 15], [0, 0, 0, 0], HOST] {
        assert_eq!(admit(&syn(src, HOST, 80), &l), Err(Refusal::Source), "{src:?}");
    }
}
