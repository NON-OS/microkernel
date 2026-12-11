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

//! The loopback packet built by the reference implementation instead, for
//! the same route.

use rand::RngCore;
use sphinx_packet::crypto::PublicKey;

/// Build the same loopback packet with the reference implementation.
///
/// Sent down the identical route, it separates two things that look alike
/// from here: a packet the network refuses, and a route the network was never
/// going to answer. Whatever happens to this one is the network behaviour
/// with the code of net.nym taken out of it.
pub fn reference_packet(
    route: &[([u8; 32], [u8; 32])],
    destination: [u8; 32],
    message: &[u8],
) -> Option<Vec<u8>> {
    use sphinx_packet::header::delays::Delay;
    use sphinx_packet::route::{
        Destination as RefDest, DestinationAddressBytes, Node as RefNode, NodeAddressBytes,
    };

    let nodes: Vec<RefNode> = route
        .iter()
        .map(|(address, key)| {
            RefNode::new(NodeAddressBytes::from_bytes(*address), PublicKey::from(*key))
        })
        .collect();
    let mut identifier = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut identifier);
    let dest = RefDest::new(DestinationAddressBytes::from_bytes(destination), identifier);
    let delays: Vec<Delay> = (0..nodes.len()).map(|_| Delay::new_from_nanos(0)).collect();
    // Built at the width and version the capsule uses, so the two packets
    // differ in how they were made and in nothing else. The builder defaults
    // to a newer version than the one we send, which would compare two
    // different things.
    let width = crate::sphinx::constants::REGULAR_PAYLOAD_SIZE;
    let version = sphinx_packet::version::Version::new(
        std::env::var("NONOS_SPHINX_VERSION").ok().and_then(|v| v.parse().ok()).unwrap_or(258),
    );
    sphinx_packet::SphinxPacketBuilder::default()
        .with_version(version)
        .with_payload_size(width)
        .build_packet(message.to_vec(), &nodes, &dest, &delays)
        .ok()
        .map(|p| p.to_bytes())
}
