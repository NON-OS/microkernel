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

//! ARP heard on the lab segment, and the lab's addresses the ARP tests share.

use crate::neigh::{hear, Heard, BROADCAST};
use nonos_raw_packet::{arp, ether};

pub(super) const LAB: [u8; 4] = [10, 9, 0, 2];
pub(super) const ME: [u8; 6] = [2, 0, 0, 0, 0, 1];
pub(super) const HOST: [u8; 6] = [2, 0, 0, 0, 0, 9];

fn arp_of(op: u16, sender: ([u8; 6], [u8; 4]), target_ip: [u8; 4]) -> Vec<u8> {
    let mut f = vec![0u8; 64];
    let h = ether::write(&mut f, BROADCAST, sender.0, ether::ARP).unwrap();
    let a =
        arp::Arp { op, sender_mac: sender.0, sender_ip: sender.1, target_mac: [0; 6], target_ip };
    let n = arp::write(&mut f[h..], &a).unwrap();
    f.truncate(h + n);
    f
}

#[test]
fn arp_for_the_lab_is_learned_and_a_question_answered() {
    let ask = arp_of(arp::REQUEST, (HOST, [10, 9, 0, 9]), LAB);
    assert_eq!(hear(&ask, LAB), Heard::Learn { ip: [10, 9, 0, 9], mac: HOST, asked: true });
    let answer = arp_of(arp::REPLY, (HOST, [10, 9, 0, 9]), LAB);
    assert_eq!(hear(&answer, LAB), Heard::Learn { ip: [10, 9, 0, 9], mac: HOST, asked: false });
    for other in [
        arp_of(arp::REQUEST, (HOST, [10, 9, 0, 9]), [10, 9, 0, 7]),
        arp_of(arp::REQUEST, (HOST, LAB), LAB),
        arp_of(arp::REQUEST, (HOST, [0; 4]), LAB),
        arp_of(arp::REQUEST, (BROADCAST, [10, 9, 0, 9]), LAB),
        vec![0u8; 60],
        vec![],
    ] {
        assert_eq!(hear(&other, LAB), Heard::Nothing);
    }
}
