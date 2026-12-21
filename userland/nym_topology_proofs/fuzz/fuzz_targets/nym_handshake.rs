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

//! The gateway handshake frames net.nym reads before any key exists,
//! compiled from the capsule by nym_topology_proofs. Reading a frame never
//! panics; a frame net.nym writes reads back to its data, whatever the data;
//! and a reply splits into key and material only at the material length,
//! the material then writing back to the bytes it came from.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nym_topology_proofs::handshake::frame::{decode, encode, PAYLOAD_TAG};
use nym_topology_proofs::handshake::parse_gateway::parse_gateway_material;
use nym_topology_proofs::handshake::sizes::{EPHEMERAL_BYTES, GATEWAY_MATERIAL_BYTES};

fn split(reply: &[u8]) {
    if let Some((key, material)) = parse_gateway_material(reply) {
        assert_eq!(reply.len(), GATEWAY_MATERIAL_BYTES, "split at another length");
        assert_eq!(key[..], reply[..EPHEMERAL_BYTES]);
        assert_eq!(
            material.to_bytes(),
            reply[EPHEMERAL_BYTES..],
            "material written back otherwise"
        );
    }
}

fuzz_target!(|data: &[u8]| {
    if let Ok(payload) = decode(data) {
        split(&payload);
    }
    split(data);
    let version = data.first().map_or(0, |&v| u64::from(v));
    let text = encode(PAYLOAD_TAG, version, data);
    assert_eq!(decode(text.as_bytes()).ok().as_deref(), Some(data), "a frame read back otherwise");
});
