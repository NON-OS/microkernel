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

//! A packet built by the code of the capsule, unwrapped hop by hop by the
//! reference, and where it stops reported.

use rand::RngCore;
use sphinx_packet::{ProcessedPacketData, SphinxPacket as RefPacket};
// The reference crate pins its own x25519 version, so its keys are the
// ones used here: passing ours would not type check, and converting at the
// boundary is what keeps the check honest about which code held which key.
use sphinx_packet::crypto::{PrivateKey as StaticSecret, PublicKey};

use crate::sphinx::node::{Destination, Node};
use crate::sphinx::packet::build_packet;

use super::fixture::{address, random_secret};

/// Build with the code of net.nym, unwrap with those of the reference, and report where
/// it stops.
pub fn run(hops: usize) -> bool {
    let secrets: Vec<StaticSecret> = (0..hops).map(|_| random_secret()).collect();
    let ours: Vec<Node> = secrets
        .iter()
        .enumerate()
        .map(|(i, s)| Node { address: address(i as u8), pub_key: PublicKey::from(s).to_bytes() })
        .collect();

    let mut identifier = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut identifier);
    let dest = Destination { address: [7u8; 32], identifier };
    let delays = vec![[0u8; 8]; hops];
    let mut initial = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut initial);

    let message = b"nonos reference cross check";
    let version = crate::sphinx::constants::PACKET_VERSION;
    let built = match build_packet(&initial, &ours, &dest, &delays, version, message) {
        Ok(p) => p,
        Err(e) => {
            println!("  our build_packet refused the route: {e:?}");
            return false;
        }
    };
    let wire = match built.to_bytes() {
        Some(b) => b,
        None => {
            println!("  our packet would not serialise");
            return false;
        }
    };
    unwrap_all(&wire, &secrets, message)
}

fn unwrap_all(wire: &[u8], secrets: &[StaticSecret], message: &[u8]) -> bool {
    let mut packet = match RefPacket::from_bytes(wire) {
        Ok(p) => p,
        Err(e) => {
            println!("  reference refused our bytes: {e}");
            return false;
        }
    };
    for (i, secret) in secrets.iter().enumerate() {
        let processed = match packet.process(secret) {
            Ok(p) => p,
            Err(e) => {
                println!("  hop {} could not process our packet: {}", i + 1, e);
                return false;
            }
        };
        match processed.data {
            ProcessedPacketData::ForwardHop { next_hop_packet, .. } => {
                if i + 1 == secrets.len() {
                    println!("  hop {} was a forward hop but should have been the last", i + 1);
                    return false;
                }
                packet = next_hop_packet;
            }
            ProcessedPacketData::FinalHop { payload, .. } => {
                return final_hop(i, payload, message, secrets.len());
            }
        }
    }
    println!("  route ran out of hops without reaching the destination");
    false
}

fn final_hop(
    i: usize,
    payload: sphinx_packet::payload::Payload,
    message: &[u8],
    hops: usize,
) -> bool {
    if i + 1 != hops {
        println!("  hop {} ended the route early", i + 1);
        return false;
    }
    match payload.recover_plaintext() {
        Ok(text) if text == message => {
            println!("  {hops} hops: message recovered intact");
            true
        }
        Ok(text) => {
            println!("  {hops} hops: recovered {} bytes, not the message sent", text.len());
            false
        }
        Err(e) => {
            println!("  {hops} hops: the last hop rejected the payload: {e}");
            false
        }
    }
}
