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

//! The IPC peer list of the v4 manifest, read by the decoder of the kernel
//! (INT-2026-001). Each case is a committed v3 manifest made v4: the
//! version word set to 4 and a peer section put before the signature
//! trailer, so everything else is the bytes of a real manifest.

use crate::capsule_manifest::decode::decode;
use crate::capsule_manifest::decode::parse::decode_with_signed_region;
use crate::capsule_manifest::error::ManifestDecodeError;
use std::fs;

fn a_committed_manifest() -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/trust/capsules");
    let mut all: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(".manifest.bin"))
        .collect();
    all.sort();
    fs::read(all.first().expect("a committed manifest")).expect("read")
}

/// The v3 bytes as v4 with `section` as the peer list.
fn v4_with(section: &[u8]) -> Vec<u8> {
    let v3 = a_committed_manifest();
    let m = decode(&v3).expect("v3 decodes");
    let at = v3.len() - signature_trailer_len(&m);
    let mut out = vec![0, 4];
    out.extend_from_slice(&v3[2..at]);
    out.extend_from_slice(section);
    out.extend_from_slice(&v3[at..]);
    out
}

fn signature_trailer_len(manifest: &crate::capsule_manifest::schema::CapsuleManifest) -> usize {
    1 + manifest.publisher_signatures.iter().map(|s| 1 + 16 + 2 + s.sig_len as usize).sum::<usize>()
}

fn section(names: &[&[u8]]) -> Vec<u8> {
    let mut s = vec![names.len() as u8];
    for n in names {
        s.push(n.len() as u8);
        s.extend_from_slice(n);
    }
    s
}

#[test]
fn a_v3_manifest_carries_no_list_and_v4_carries_its_own() {
    let v3 = decode(&a_committed_manifest()).expect("v3");
    assert_eq!(v3.schema_version, 3);
    assert!(v3.ipc_peers.is_none(), "v3 has no list");
    let v4 = decode(&v4_with(&section(&[b"net.nym", b"vfs_pool"]))).expect("v4");
    assert_eq!(v4.schema_version, 4);
    let peers = v4.ipc_peers.expect("v4 has a list");
    let names: Vec<&str> = peers.iter().map(|p| p.as_str()).collect();
    assert_eq!(names, ["net.nym", "vfs_pool"]);
    let empty = decode(&v4_with(&section(&[]))).expect("an empty list");
    assert_eq!(empty.ipc_peers.map(|p| p.len()), Some(0), "empty reaches nothing");
}

#[test]
fn a_bad_peer_section_is_refused() {
    let err = |s: &[u8]| decode(&v4_with(s)).err();
    let too_many: Vec<Vec<u8>> = (0..65).map(|i| format!("svc{i}").into_bytes()).collect();
    let refs: Vec<&[u8]> = too_many.iter().map(|v| v.as_slice()).collect();
    assert_eq!(err(&section(&refs)), Some(ManifestDecodeError::PeerCount));
    assert_eq!(err(&section(&[b""])), Some(ManifestDecodeError::PeerNameLen));
    assert_eq!(err(&section(&[&[b'a'; 49]])), Some(ManifestDecodeError::PeerNameLen));
    assert_eq!(err(&section(&[&[0xff, 0xfe]])), Some(ManifestDecodeError::PeerNameNotUtf8));
    assert_eq!(err(&section(&[b"net.nym", b"net.nym"])), Some(ManifestDecodeError::DuplicatePeer));
    assert!(decode(&v4_with(&section(&[&[b'a'; 48]]))).is_ok(), "48 bytes is the limit");
    let mut v5 = v4_with(&section(&[]));
    v5[1] = 5;
    assert_eq!(decode(&v5).err(), Some(ManifestDecodeError::SchemaVersion));
}

#[test]
fn the_signature_boundary_includes_every_declared_field() {
    let v3 = a_committed_manifest();
    let body_len = v3.len() - signature_trailer_len(&decode(&v3).expect("v3"));
    let peers = section(&[b"net.nym", b"vfs_pool"]);
    let v4 = v4_with(&peers);
    for (wire, expected_len) in [(&v3, body_len), (&v4, body_len + peers.len())] {
        let (manifest, signed) = decode_with_signed_region(wire).expect("complete manifest");
        assert_eq!(signed, &wire[..expected_len]);
        assert_eq!(wire[expected_len] as usize, manifest.publisher_signatures.len());
        assert_eq!(&wire[expected_len..], &v3[body_len..]);
    }
    assert_eq!(&v4[body_len..body_len + peers.len()], &peers);
}

#[test]
fn an_incomplete_or_extended_manifest_has_no_signed_region() {
    let mut bytes = v4_with(&section(&[b"net.nym"]));
    for len in 0..bytes.len() {
        assert!(decode_with_signed_region(&bytes[..len]).is_err(), "prefix length {len}");
    }
    bytes.push(0);
    assert_eq!(decode_with_signed_region(&bytes).err(), Some(ManifestDecodeError::TrailingBytes));
}
