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
//! A message sealed to the address of this client opens, and only to it: the
//! the opening of capsule is the exact inverse of its sealing; a payload sealed
//! to another key yields no fragment that reassembles; and a repliable
//! message, split into packets and opened in any order, gives back the data
//! that was sent, past the sender tag and reply blocks.

use crate::crypto::x25519_public;
use crate::message::{data_of, prepare_built, repliable_data, ACK_OVERHEAD, PLAINTEXT_PER_PACKET};
use crate::payload::{build_payload, open_payload, Unopened};
use crate::reply::{Collected, Reassembly};

const SECRET: [u8; 32] = [0x42; 32];

fn our_public() -> [u8; 32] {
    let mut public = [0u8; 32];
    assert!(x25519_public(&SECRET, &mut public).is_ok());
    public
}

fn ack() -> Vec<u8> {
    (0..ACK_OVERHEAD).map(|i| (i * 7) as u8).collect()
}

#[test]
fn opening_is_the_inverse_of_sealing() {
    let fragment: Vec<u8> = (0..1500u32).map(|i| (i % 251) as u8).collect();
    let sealed = build_payload(&ack(), &our_public(), &fragment).ok().unwrap();
    assert_eq!(sealed.len(), ACK_OVERHEAD + 32 + fragment.len());
    assert_ne!(&sealed[ACK_OVERHEAD + 32..], &fragment[..], "the fragment travels sealed");
    let opened = open_payload(&sealed, &SECRET).unwrap();
    assert_eq!(opened.ack, ack());
    assert_eq!(opened.fragment, fragment);
}

#[test]
fn a_payload_sealed_to_another_key_does_not_reassemble() {
    let message = repliable_data(&[3; 16], &[], b"for someone else");
    let packets = prepare_built(message, 77).unwrap();
    let mut other = [0u8; 32];
    assert!(x25519_public(&[0x17; 32], &mut other).is_ok());
    let sealed = build_payload(&ack(), &other, &packets.fragments[0]).ok().unwrap();
    let opened = open_payload(&sealed, &SECRET).unwrap();
    assert_ne!(opened.fragment, packets.fragments[0]);
    let mut pending = Reassembly::new();
    assert!(!matches!(pending.collect(1, &opened.fragment, 0), Collected::Complete(_)));
    let short = open_payload(&sealed[..ACK_OVERHEAD + 32], &SECRET).err();
    assert_eq!(short, Some(Unopened::Short), "nothing past the key");
}

#[test]
fn a_message_in_packets_opened_in_any_order_gives_its_data() {
    let data: Vec<u8> = (0..(PLAINTEXT_PER_PACKET * 3 + 99)).map(|i| (i % 253) as u8).collect();
    let blocks = vec![vec![9u8; crate::message::types::SURB_BASE_BYTES + 3 * 16]; 4];
    let message = repliable_data(&[5; 16], &blocks, &data);
    let packets = prepare_built(message, 1234).unwrap();
    assert!(packets.fragments.len() >= 4);
    let mut order: Vec<usize> = (0..packets.fragments.len()).collect();
    order.rotate_left(2);
    order.swap(0, 1);
    let mut pending = Reassembly::new();
    let mut got = None;
    for i in order {
        let sealed = build_payload(&ack(), &our_public(), &packets.fragments[i]).ok().unwrap();
        let opened = open_payload(&sealed, &SECRET).unwrap();
        if let Collected::Complete(message) = pending.collect(1, &opened.fragment, 0) {
            got = Some(message);
        }
    }
    let message = got.expect("every fragment arrived, so the message is whole");
    assert_eq!(data_of(&message), Some(&data[..]));
}

#[test]
fn only_repliable_data_is_read() {
    let mut padded = vec![2u8, 1, 0, 0];
    assert_eq!(data_of(&padded), None, "a reply is not a message to this address");
    padded = repliable_data(&[1; 16], &[], b"x");
    padded[17] = 4;
    padded.push(1);
    assert_eq!(data_of(&padded), None, "reply blocks alone carry no data");
    assert_eq!(data_of(&[0, 0, 0]), None, "no padding marker");
}
