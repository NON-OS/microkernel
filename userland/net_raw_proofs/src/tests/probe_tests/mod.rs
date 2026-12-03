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

//! lab.probe against net.raw: what it sends is admitted, what it hears read.

mod answers;

use crate::lab::parse as lab;
use crate::probe::{syn, SOURCE_PORT};
use nonos_raw_packet::admit::{admit, Lab};
use nonos_raw_packet::{ether, ipv4, tcp};

const ME: [u8; 4] = [10, 9, 0, 15];
const HOST: [u8; 4] = [10, 9, 0, 2];

fn answer(src: [u8; 4], dst: [u8; 4], from_port: u16, to_port: u16, flags: u8) -> Vec<u8> {
    let mut f = vec![0u8; 60];
    let e = ether::write(&mut f, [2; 6], [4; 6], ether::IPV4).unwrap();
    let h = ipv4::write(&mut f[e..], 1, 64, ipv4::PROTO_TCP, src, dst, tcp::MIN_HEADER).unwrap();
    let bare = tcp::Bare {
        src,
        dst,
        src_port: from_port,
        dst_port: to_port,
        seq: 5,
        ack: 6,
        flags,
        window: 1,
    };
    let t = tcp::write(&mut f[e + h..], &bare).unwrap();
    f.truncate(e + h + t);
    f
}

#[test]
fn the_probe_sends_what_net_raw_admits() {
    let c = lab(Some("10.9.0.15"), Some("10.9.0.0/24")).unwrap();
    let nets: Vec<_> = c.nets().collect();
    let mut out = [0u8; 64];
    let n = syn(&mut out, ME, HOST, 9000, 7).unwrap();
    let a = admit(&out[..n], &Lab { addr: c.addr, nets: &nets }).expect("admitted");
    assert_eq!((a.proto, a.dst), (ipv4::PROTO_TCP, HOST));
    let ip = ipv4::parse(&out[..n]).unwrap();
    let t = tcp::parse(ip.payload(&out[..n]), ME, HOST).unwrap();
    assert_eq!((t.src_port, t.dst_port, t.flags), (SOURCE_PORT, 9000, tcp::SYN));
}
