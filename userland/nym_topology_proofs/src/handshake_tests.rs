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

//! The handshake frames net.nym sends and reads: a frame it writes reads
//! back to its data, a `handshakeError` is a refusal, and only a reply of
//! exactly the gateway's material length splits into key and material.

use crate::handshake::frame::{decode, encode, HandshakeFrameError, PAYLOAD_TAG};
use crate::handshake::material::Material;
use crate::handshake::parse_gateway::parse_gateway_material;
use crate::handshake::sizes::GATEWAY_MATERIAL_BYTES;

#[test]
fn a_frame_written_reads_back_to_its_data() {
    for data in [&[][..], &[0u8, 255, 34, 92][..], &[7u8; GATEWAY_MATERIAL_BYTES][..]] {
        let text = encode(PAYLOAD_TAG, 1, data);
        assert_eq!(decode(text.as_bytes()), Ok(data.to_vec()), "{text}");
    }
}

#[test]
fn a_handshake_error_is_a_refusal_and_a_frame_with_no_data_is_malformed() {
    let refused = br#"{"type":"handshakeError","message":"no"}"#;
    assert_eq!(decode(refused), Err(HandshakeFrameError::Refused));
    for bad in [&br#"{"type":"handshakePayload"}"#[..], br#"{"data":[1,2]}"#, b"", b"{"] {
        assert_eq!(
            decode(bad),
            Err(HandshakeFrameError::Malformed),
            "{:?}",
            String::from_utf8_lossy(bad)
        );
    }
}

#[test]
fn only_the_material_length_splits_into_key_and_material() {
    let reply: Vec<u8> = (0..GATEWAY_MATERIAL_BYTES as u8).collect();
    let (key, material) = parse_gateway_material(&reply).expect("124 bytes split");
    assert_eq!(key[..], reply[..32]);
    assert_eq!(material.to_bytes(), reply[32..]);
    assert_eq!(material.nonce[..], reply[GATEWAY_MATERIAL_BYTES - 12..]);
    for len in [0, 123, 125, 200] {
        assert!(parse_gateway_material(&vec![1u8; len]).is_none(), "{len} bytes");
    }
    assert!(Material::from_bytes(&reply[..91]).is_none());
    let long = [&reply[32..], &[0u8][..]].concat();
    assert!(Material::from_bytes(&long).is_none(), "material one byte long is not material");
}
