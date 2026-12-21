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

//! The acknowledgement net.nym sends with each fragment, peeled by the
//! Sphinx of Nym (sphinx-packet 0.6.0) as the mixes carry it home: the
//! address it enters at leads it, and the last hop finds the encrypted
//! fragment id, addressed back to this client.

use sphinx_packet::SphinxPacket as Reference;

use crate::ack::build::build_surb_ack;
use crate::ack::plaintext::ack_plaintext;
use crate::ack::types::PADDED_ADDRESS_BYTES;
use crate::sphinx_oracle_tests::{delays, peel, route};

const HOME: [u8; 32] = [0xa7; 32];
const KEY: [u8; 16] = [0x61; 16];

#[test]
fn the_reference_carries_an_ack_of_net_nym_home() {
    for hops in 1..=5 {
        let (route, delays) = (route(hops), delays(hops));
        let frag = [hops as u8; 5];
        let ack = build_surb_ack(&route, &delays, &HOME, &KEY, frag).ok().expect("built");
        let (address, packet) = ack.split_at(PADDED_ADDRESS_BYTES);
        assert_eq!(address, &route[0].address[..PADDED_ADDRESS_BYTES], "{hops} hops: first hop");
        assert!(Reference::from_bytes(packet).is_ok(), "{hops} hops: a packet the reference reads");
        let (home, identifier, got) = peel(packet.to_vec(), &route, &delays);
        assert_eq!((home, identifier), (HOME, [0; 16]), "{hops} hops: addressed home");
        let want = ack_plaintext(&KEY, frag).ok().expect("plaintext");
        assert_eq!(got, want, "{hops} hops: the fragment id as sealed");
    }
}
