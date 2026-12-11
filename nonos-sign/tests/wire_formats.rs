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

//! docs/wire-formats.md against the committed 0.9.4 chain, through the
//! decoders the kernel and the signer run: a certificate trailer names no
//! key, a manifest trailer does, and the 0.9.4 manifests are schema 3, with
//! no IPC peer list (the signer now writes schema 4: body_peer_tests.rs).

use nonos_capsule_sign::verify::decode::{decode_cert, decode_manifest};

fn committed(suffix: &str) -> Vec<(String, Vec<u8>)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../nonos-data/trust/capsules");
    let mut out: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .expect("the committed capsules")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(suffix))
        .map(|n| {
            let bytes = std::fs::read(format!("{dir}/{n}")).expect("a committed file");
            (n, bytes)
        })
        .collect();
    out.sort();
    assert!(out.len() > 100, "{suffix}: {} files", out.len());
    out
}

#[test]
fn a_certificate_trailer_names_no_key() {
    for (name, bytes) in committed(".nonos_id_cert.bin") {
        let c = decode_cert(&bytes).expect(&name);
        let sigs = &c.trust_anchor_signatures;
        let without_id: usize = 1 + sigs.iter().map(|s| 1 + 2 + s.sig.len()).sum::<usize>();
        assert_eq!(bytes.len() - c.signed_region_len, without_id, "{name}");
        assert_eq!(sigs.len(), 2, "{name}: Ed25519 and ML-DSA-65");
    }
}

#[test]
fn a_manifest_trailer_names_its_keys() {
    for (name, bytes) in committed(".manifest.bin") {
        let m = decode_manifest(&bytes).expect(&name);
        let sigs = &m.publisher_signatures;
        let with_id: usize = 1 + sigs.iter().map(|s| 1 + 16 + 2 + s.sig.len()).sum::<usize>();
        assert_eq!(bytes.len() - m.signed_region_len, with_id, "{name}");
    }
}

#[test]
fn the_release_manifests_are_schema_3_with_no_peer_list() {
    for (name, bytes) in committed(".manifest.bin") {
        assert_eq!(u16::from_be_bytes([bytes[0], bytes[1]]), 3, "{name}");
        let m = decode_manifest(&bytes).expect(&name);
        assert!(m.ipc_peers.is_none(), "{name}: no peer list");
    }
}
