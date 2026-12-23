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

//! A reply block net.nym builds, read and used by the Sphinx of Nym
//! (sphinx-packet 0.6.0) the way the far end answers through it, and the
//! reply peeled by each hop home. Only the same header, first hop and key
//! seeds on both sides bring the answer back to the client unchanged.

use sphinx_packet::SURB as Reference;

use crate::sphinx::constants::REGULAR_PAYLOAD_SIZE;
use crate::sphinx_oracle_tests::{delays, peel, route};
use crate::surb::build::build_surb;
use crate::surb::bytes::surb_bytes;
use crate::surb::types::SURB_KEY_BYTES;

const HOME: [u8; 32] = [0xc1; 32];

#[test]
fn the_reference_answers_through_a_reply_block_of_net_nym() {
    for hops in 1..=5 {
        let (route, delays) = (route(hops), delays(hops));
        let block = build_surb(&route, &delays, &HOME).ok().expect("net.nym builds it");
        let bytes = surb_bytes(&block);
        // The far end strips the reply key and hands the rest to Sphinx.
        let surb = Reference::from_bytes(&bytes[SURB_KEY_BYTES..]).expect("the reference reads it");
        assert!(surb.uses_key_seeds(), "{hops} hops: seeds, as version 259 says");
        assert_eq!(surb.materials_count(), hops, "{hops} hops: one seed a hop");
        assert_eq!(surb.first_hop().to_bytes(), route[0].address, "{hops} hops: first hop");

        let answer = [0x3cu8; 600];
        let (packet, first) = surb.use_surb(&answer, REGULAR_PAYLOAD_SIZE).expect("used");
        assert_eq!(first.to_bytes(), route[0].address);
        let (address, identifier, got) = peel(packet.to_bytes(), &route, &delays);
        assert_eq!(address, HOME, "{hops} hops: the reply comes home");
        assert_eq!(identifier, [0; 16], "{hops} hops: the identifier is left zero");
        assert_eq!(got, answer, "{hops} hops: the answer arrives unchanged");
    }
}

// The layout is the reply key, then exactly what the reference reads.
#[test]
fn a_reply_block_reads_back_to_the_same_bytes() {
    let (route, delays) = (route(3), delays(3));
    let block = build_surb(&route, &delays, &HOME).ok().expect("built");
    let bytes = surb_bytes(&block);
    let surb = Reference::from_bytes(&bytes[SURB_KEY_BYTES..]).expect("read");
    assert_eq!(surb.to_bytes(), bytes[SURB_KEY_BYTES..]);
    assert_eq!(bytes[..SURB_KEY_BYTES], block.key);
}

#[test]
fn two_reply_blocks_for_one_route_share_neither_key_nor_header() {
    let (route, delays) = (route(3), delays(3));
    let a = build_surb(&route, &delays, &HOME).ok().expect("built");
    let b = build_surb(&route, &delays, &HOME).ok().expect("built");
    assert_ne!(a.key, b.key, "each block has its own reply key");
    assert_ne!(a.header[..], b.header[..], "its own header");
    assert!(a.payload_key_seeds != b.payload_key_seeds, "and its own route secret");
}
