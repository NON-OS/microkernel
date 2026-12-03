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

//! A frame off the lab card read as ARP: never a panic, and a host learned
//! only from ARP that names the lab card's address, from a real sender.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_raw_proofs::neigh::{hear, Heard, BROADCAST};
use nonos_raw_packet::{arp, ether};

const LAB: [u8; 4] = [10, 9, 0, 2];

fuzz_target!(|data: &[u8]| {
    let Heard::Learn { ip, mac, asked } = hear(data, LAB) else { return };
    assert!(ip != [0; 4] && ip != LAB && mac != BROADCAST);
    let f = ether::parse(data).expect("an ethernet frame");
    assert_eq!(f.ethertype, ether::ARP);
    let a = arp::parse(&data[f.payload_at..]).expect("ARP");
    assert_eq!(a.target_ip, LAB);
    assert_eq!(asked, a.op == arp::REQUEST);
});
