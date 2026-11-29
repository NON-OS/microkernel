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

//! The service's virtual hop, and the cells that open a stream to it.

use super::vector;
use alloc::vec::Vec;

/*
 * The virtual hop: the 128 hop key bytes above build it, a BEGIN sealed
 * to it matches the reference byte for byte, and the service's CONNECTED
 * opens on it, with the SENDME digest it records.
 */
#[test]
fn the_virtual_hop_seals_and_opens_as_the_reference_does() {
    use crate::circuit::{open, seal, Hop};
    let v = vector();
    let keys: [u8; 128] = v["expanded"].clone().try_into().unwrap();

    let mut hops = alloc::vec![Hop::onion(&keys)];
    let mut payload = [0u8; 509];
    payload[0] = 1;
    payload[3..5].copy_from_slice(&1u16.to_be_bytes());
    payload[9..11].copy_from_slice(&4u16.to_be_bytes());
    payload[11..15].copy_from_slice(b":80\0");
    seal(&mut hops, 0, &mut payload).expect("hop 0");
    assert_eq!(payload.to_vec(), v["hop_begin"]);

    let mut back: [u8; 509] = v["hop_connected"].clone().try_into().unwrap();
    let opened = open(&mut hops, &mut back).expect("the service's cell opens");
    assert_eq!(opened.hop, 0);
    assert_eq!(back[0], 4);
    assert_eq!(hops[0].last_seen.to_vec(), v["hop_connected_digest"]);
}

#[test]
fn an_onion_begin_names_no_host_and_carries_no_flags() {
    use crate::onion::cells::begin_onion;
    assert_eq!(begin_onion(80), b":80\0".to_vec());
    assert_eq!(begin_onion(443), b":443\0".to_vec());
    assert_eq!(begin_onion(1), b":1\0".to_vec());
    assert_eq!(begin_onion(65535), b":65535\0".to_vec());
}

#[test]
fn only_the_three_rendezvous_replies_go_to_a_lookup() {
    use crate::onion::cells::is_onion_reply;
    let replies: Vec<u8> = (0..=255u8).filter(|c| is_onion_reply(*c)).collect();
    assert_eq!(replies, [37, 39, 40]);
}
