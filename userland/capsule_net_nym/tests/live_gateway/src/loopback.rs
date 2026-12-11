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

//! One Sphinx packet, the capsule or those of the reference, routed through real
//! mixes back to the gateway of the sender.

use rand::RngCore;

use crate::sphinx;

use super::live_wire::LiveWire;
use super::send::send_and_wait;

/// Send one real Sphinx packet through three real mixes and back to the sender.
///
/// The route ends at the gateway of the sender with its identity as the
/// destination, so if the packet is well formed the network hands it back and
/// the gateway pushes it to the sender. Nothing about that can succeed unless
/// the header is correct at every hop.
pub(super) fn loopback(wire: &mut LiveWire, shared: &[u8; 32], own_public: &[u8; 32], spec: &str) {
    use sphinx::node::{Destination, Node};
    use sphinx::packet::build_packet;

    // spec is "ip:port:b58key,ip:port:b58key,..." for mix1,mix2,mix3,gateway
    let hops: Vec<Node> = spec
        .split(',')
        .map(|h| {
            let p: Vec<&str> = h.split(':').collect();
            let ip: Vec<u8> = p[0].split('.').map(|o| o.parse::<u8>().unwrap()).collect();
            let port: u16 = p[1].parse().unwrap();
            let key: [u8; 32] = bs58::decode(p[2]).into_vec().unwrap().try_into().unwrap();
            let mut addr = [0u8; 32];
            addr[0] = 4;
            addr[1..3].copy_from_slice(&port.to_be_bytes());
            addr[3..7].copy_from_slice(&ip);
            Node { address: addr, pub_key: key }
        })
        .collect();
    println!("route: {} hops", hops.len());

    let mut ident = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut ident);
    let dest = Destination { address: *own_public, identifier: ident };
    let delays = vec![[0u8; 8]; hops.len()];
    let mut secret = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut secret);

    let msg = b"nonos sphinx loopback";
    // With NONOS_REF set the packet comes from the reference implementation
    // instead of ours, down the same route to the same destination.
    if std::env::var("NONOS_REF").is_ok() {
        let spec: Vec<([u8; 32], [u8; 32])> = hops.iter().map(|h| (h.address, h.pub_key)).collect();
        match crate::oracle::reference_packet(&spec, *own_public, msg) {
            Some(bytes) => {
                println!("built REFERENCE sphinx packet: {} bytes", bytes.len());
                return send_and_wait(wire, shared, &hops[0].address, &bytes);
            }
            None => {
                println!("reference refused to build the packet");
                return;
            }
        }
    }
    // The version the shipping constant names, not a hand-written one: a hop
    // reads this to decide how to derive its payload key, so a route built
    // with any other value is not the route the capsule builds.
    let version = sphinx::constants::PACKET_VERSION;
    let packet = match build_packet(&secret, &hops, &dest, &delays, version, msg) {
        Ok(p) => p,
        Err(e) => {
            println!("build_packet failed: {:?}", e);
            return;
        }
    };
    let bytes = packet.to_bytes().expect("wire");
    println!("built sphinx packet: {} bytes", bytes.len());
    send_and_wait(wire, shared, &hops[0].address, &bytes);
}
