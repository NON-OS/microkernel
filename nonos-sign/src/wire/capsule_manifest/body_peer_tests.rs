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

//! The v4 signed region ends with the IPC peer list, and verify reads it
//! back through the decoder of the kernel (INT-2026-001). No key: one
//! Ed25519 signature of zero bytes stands in, which decoding does not check.

use super::encode_signed_region;
use crate::verify::decode::decode_manifest;
use crate::wire::capsule_manifest::inputs::{CapsuleManifestInputs, VersionInput};

fn input(peers: &[&str]) -> CapsuleManifestInputs {
    CapsuleManifestInputs {
        nonos_id_cert_id: [1; 32],
        namespace: "systems.nonos.test".into(),
        version: VersionInput { major: 1, minor: 0, patch: 0 },
        target_triple: "x86_64-nonos-user".into(),
        payload_hash: [2; 32],
        required_caps: 1,
        optional_caps: 0,
        endpoints: vec![],
        ipc_peers: peers.iter().map(|p| p.to_string()).collect(),
    }
}

#[test]
fn the_region_is_v4_and_ends_with_the_peer_list() {
    let region = encode_signed_region(&input(&["net.nym", "vfs_pool"])).expect("encode");
    assert_eq!(&region[..2], &[0, 4], "schema 4");
    let tail = [&[2u8, 7][..], b"net.nym", &[8], b"vfs_pool"].concat();
    assert!(region.ends_with(&tail), "count, then each length and name");
    let mut whole = region.clone();
    whole.extend_from_slice(&[1, 0x01]);
    whole.extend_from_slice(&[0; 16]);
    whole.extend_from_slice(&64u16.to_be_bytes());
    whole.extend_from_slice(&[0; 64]);
    let back = decode_manifest(&whole).expect("decodes");
    assert_eq!(back.ipc_peers, Some(vec!["net.nym".to_string(), "vfs_pool".to_string()]));
    assert_eq!(back.signed_region_len, region.len());
}

#[test]
fn a_bad_list_is_not_encoded() {
    let seventeen: Vec<String> = (0..33).map(|i| format!("s{i}")).collect();
    let refs: Vec<&str> = seventeen.iter().map(|s| s.as_str()).collect();
    assert!(encode_signed_region(&input(&refs)).is_err(), "33 peers");
    assert!(encode_signed_region(&input(&[""])).is_err(), "an empty name");
    assert!(encode_signed_region(&input(&[&"a".repeat(49)])).is_err(), "49 bytes");
    assert!(encode_signed_region(&input(&["a", "a"])).is_err(), "named twice");
    assert!(encode_signed_region(&input(&[])).is_ok(), "an empty list reaches nothing");
}
