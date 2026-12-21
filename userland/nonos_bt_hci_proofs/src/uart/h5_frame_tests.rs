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

//! What a Three-wire side takes from a frame (Vol 4, Part D): the CRC by
//! its known answer, not only by its round trip; no frame cut inside an
//! escape; no reliable packet of a kind HCI does not carry; and link
//! control only when it comes unreliable.

use super::h5_pair::Pair;
use nonos_bt_hci::uart::h5::header::{Header, LINK_CONTROL};
use nonos_bt_hci::uart::h5::slip::encode;
use nonos_bt_hci::uart::h5::{build, crc, Deslip, H5};

#[test]
fn the_crc_is_ccitt_from_all_ones_sent_bit_reversed() {
    // CRC-16/MCRF4XX checks "123456789" as 0x6F91; reversed, 0x89F6.
    assert_eq!(crc(b"123456789"), 0x89f6);
}

#[test]
fn a_frame_cut_inside_an_escape_is_dropped_and_counted() {
    let mut d = Deslip::default();
    let line = [0xc0, 0x01, 0xdb, 0xc0, 0xc0, 0x02, 0xc0];
    let got: Vec<Vec<u8>> = line.iter().filter_map(|&b| d.push(b)).collect();
    assert_eq!(got, [vec![0x02]]);
    assert_eq!(d.dropped, 1);
}

fn packet(seq: u8, reliable: bool, kind: u8, payload: &[u8]) -> Vec<u8> {
    let h = Header { seq, ack: 0, dic: false, reliable, kind, len: 0 };
    encode(&build(h, payload).unwrap(), false)
}

#[test]
fn a_reliable_packet_of_a_kind_hci_does_not_carry_is_not_delivered() {
    let mut p = Pair::new(0);
    assert!(p.until(1_000, |p| p.a.active() && p.b.active()));
    p.a.inbox.clear();
    p.a.feed(&packet(0, true, 14, &[0x01]), p.now);
    assert!(p.a.inbox.is_empty(), "{:?}", p.a.inbox);
}

fn answers_sync(reliable: bool) -> bool {
    let mut h5 = H5::default();
    h5.feed(&packet(0, reliable, LINK_CONTROL, &[0x01, 0x7e]), 0);
    let line: Vec<u8> = (0..4).filter_map(|t| h5.poll_out(t * 250, 250)).flatten().collect();
    line.windows(2).any(|w| w == [0x02, 0x7d])
}

#[test]
fn link_control_is_taken_only_unreliable() {
    assert!(answers_sync(false), "an unreliable SYNC is answered");
    assert!(!answers_sync(true), "a reliable one is not");
}
