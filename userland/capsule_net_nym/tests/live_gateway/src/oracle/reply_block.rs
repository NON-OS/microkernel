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

//! A reply block the capsule builds, checked for the width and header the
//! far end reads.

use sphinx_packet::crypto::PublicKey;

use super::fixture::{address, random_secret};

/// Check a reply block the way the far end reads one.
///
/// A recipient parses every attached block before it looks at the request,
/// and slices them at a fixed width, so a block that is the wrong length or
/// whose header will not parse takes the whole message down with it. Nothing
/// says so: the packets are still acknowledged, because the acknowledgement
/// is lifted out of the payload before any of this is read.
pub fn check_surb() -> bool {
    use crate::sphinx::constants::{HEADER_SIZE, NODE_ADDRESS_LENGTH, PAYLOAD_KEY_SIZE};
    use crate::surb::{build_surb, surb_bytes, SURB_KEY_BYTES};

    let hops: Vec<crate::sphinx::node::Node> = (0..4)
        .map(|i| crate::sphinx::node::Node {
            address: address(i as u8),
            pub_key: PublicKey::from(&random_secret()).to_bytes(),
        })
        .collect();
    let delays = vec![[0u8; 8]; hops.len()];
    let surb = match build_surb(&hops, &delays, &[9u8; 32]) {
        Ok(surb) => surb,
        Err(e) => {
            println!("  our build_surb refused the route home: {e:?}");
            return false;
        }
    };
    let bytes = surb_bytes(&surb);

    // The width the far end slices at: key, header, first hop, one payload
    // key per hop of a four hop route home.
    let expected = SURB_KEY_BYTES + HEADER_SIZE + NODE_ADDRESS_LENGTH + 4 * PAYLOAD_KEY_SIZE;
    if bytes.len() != expected {
        println!("  reply block is {} bytes, the far end slices at {}", bytes.len(), expected);
        return false;
    }

    let header = &bytes[SURB_KEY_BYTES..SURB_KEY_BYTES + HEADER_SIZE];
    match sphinx_packet::header::SphinxHeader::from_bytes(header) {
        Ok(_) => {
            println!("  reply block: {expected} bytes, header parses");
            true
        }
        Err(e) => {
            println!("  the reference could not parse our reply block header: {e}");
            false
        }
    }
}
