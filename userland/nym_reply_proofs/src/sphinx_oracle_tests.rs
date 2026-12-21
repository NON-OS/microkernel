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

//! Packets net.nym builds, peeled by the Sphinx of Nym (sphinx-packet
//! 0.6.0) the way each mix and the last gateway peel them. Only the same
//! key derivations, header layout and payload layers on both sides let
//! every hop find its next address, and the last one the message.

extern crate alloc;
use alloc::vec::Vec;

use sphinx_packet::crypto::PrivateKey;
use sphinx_packet::packet::ProcessedPacketData;
use sphinx_packet::SphinxPacket as Reference;

use crate::sphinx::constants::PACKET_VERSION;
use crate::sphinx::node::{Destination, Node};
use crate::sphinx::packet::build_packet;

pub(crate) fn secret(hop: usize) -> [u8; 32] {
    core::array::from_fn(|i| (hop * 31 + i * 7 + 1) as u8)
}

pub(crate) fn route(hops: usize) -> Vec<Node> {
    (0..hops)
        .map(|h| {
            let mut address = [0u8; 32];
            address[..7].copy_from_slice(&[4, 0x06, 0xfd, 203, 0, 113, h as u8 + 1]);
            let public = x25519_dalek::PublicKey::from(&PrivateKey::from(secret(h)));
            Node { address, pub_key: public.to_bytes() }
        })
        .collect()
}

pub(crate) fn delays(hops: usize) -> Vec<[u8; 8]> {
    (0..hops).map(|h| (50u64 * (h as u64 + 1)).to_be_bytes()).collect()
}

/// Peel `bytes` hop by hop; the destination, identifier and message the
/// last hop finds.
pub(crate) fn peel(
    mut bytes: Vec<u8>,
    route: &[Node],
    delays: &[[u8; 8]],
) -> ([u8; 32], [u8; 16], Vec<u8>) {
    for h in 0..route.len() {
        let packet = Reference::from_bytes(&bytes).expect("a packet the reference reads");
        let out = packet.process(&PrivateKey::from(secret(h))).expect("hop opens it");
        assert_eq!(out.version.to_bytes(), PACKET_VERSION, "hop {h} reads another version");
        match out.data {
            ProcessedPacketData::ForwardHop { next_hop_packet, next_hop_address, delay } => {
                assert!(h + 1 < route.len(), "hop {h} forwards past the route");
                assert_eq!(next_hop_address.to_bytes(), route[h + 1].address, "hop {h} next");
                assert_eq!(delay.to_bytes(), delays[h], "hop {h} delay");
                bytes = next_hop_packet.to_bytes();
            }
            ProcessedPacketData::FinalHop { destination, identifier, payload } => {
                assert_eq!(h + 1, route.len(), "hop {h} of {} ends the route", route.len());
                let message = payload.recover_plaintext().expect("the payload opens");
                return (destination.as_bytes(), identifier, message);
            }
        }
    }
    panic!("the route ended without a final hop");
}

#[test]
fn every_hop_of_the_reference_peels_a_packet_of_net_nym() {
    let dest = Destination { address: [0xd5; 32], identifier: core::array::from_fn(|i| i as u8) };
    for hops in 1..=5 {
        for message in [&b"hello mixnet"[..], &[0x42u8; 1000][..]] {
            let (route, delays) = (route(hops), delays(hops));
            let built = build_packet(&[0x11; 32], &route, &dest, &delays, PACKET_VERSION, message)
                .ok()
                .expect("net.nym builds it");
            let bytes = built.to_bytes().expect("and lays it out");
            let (address, identifier, got) = peel(bytes, &route, &delays);
            assert_eq!((address, identifier), (dest.address, dest.identifier), "{hops} hops");
            assert_eq!(got, message, "{hops} hops, {} bytes", message.len());
        }
    }
}

// A hop with the wrong key cannot open what was sealed for another.
#[test]
fn a_hop_with_another_key_cannot_open_it() {
    let dest = Destination { address: [0xd5; 32], identifier: [7; 16] };
    let (route, delays) = (route(3), delays(3));
    let built = build_packet(&[0x22; 32], &route, &dest, &delays, PACKET_VERSION, b"x")
        .ok()
        .expect("built");
    let packet = Reference::from_bytes(&built.to_bytes().expect("laid out")).expect("read");
    assert!(packet.process(&PrivateKey::from(secret(1))).is_err());
}
