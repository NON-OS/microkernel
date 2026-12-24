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

//! Any bytes as a capsule manifest: the kernel's decoder never panics, and it
//! accepts exactly what the host signer's decoder accepts. A manifest it
//! accepts holds to every bound of the format: a name, a triple and each
//! endpoint and peer name 1 to its limit and UTF-8, no more endpoints, peers
//! or signatures than the limits, no endpoint or peer twice, no capability
//! both required and optional, each signature of its algorithm's length. And
//! the signer, given what the kernel read, writes the same bytes back, so the
//! kernel reads every field and no byte it did not account for. The signer
//! writes only the current schema, so a v3 manifest, which every manifest the
//! tree holds still is, comes back as the same bytes but for its version and
//! the empty peer list the current schema adds.

#![no_main]

use admission_proofs::capsule_manifest::decode::decode;
use admission_proofs::capsule_manifest::schema::{
    CapsuleManifest, EndpointKind, MANIFEST_SCHEMA_V3, MANIFEST_SCHEMA_VERSION, MAX_ENDPOINTS,
    MAX_ENDPOINT_NAME_LEN, MAX_IPC_PEERS, MAX_NAMESPACE_LEN, MAX_PUBLISHER_SIGNATURES,
    MAX_TARGET_TRIPLE_LEN,
};
use admission_proofs::crypto::asymmetric::alg_id::sig_len;
use libfuzzer_sys::fuzz_target;
use nonos_capsule_sign::algs::AlgId;
use nonos_capsule_sign::verify::decode::decode_manifest;
use nonos_capsule_sign::wire::capsule_manifest as wire;

fn text(bytes: &[u8], len: u8, max: usize) -> String {
    let n = len as usize;
    assert!((1..=max).contains(&n), "a length of {n} outside 1..={max}");
    String::from_utf8(bytes[..n].to_vec()).expect("a name the kernel took is UTF-8")
}

fn bounds(m: &CapsuleManifest) {
    assert!(m.endpoints.len() <= MAX_ENDPOINTS);
    assert!(
        m.publisher_signatures.len() >= 1
            && m.publisher_signatures.len() <= MAX_PUBLISHER_SIGNATURES
    );
    assert_eq!(m.required_caps & m.optional_caps, 0, "a capability both required and optional");
    for (i, e) in m.endpoints.iter().enumerate() {
        text(&e.name, e.name_len, MAX_ENDPOINT_NAME_LEN);
        for f in &m.endpoints[..i] {
            assert!(
                !(f.kind == e.kind
                    && f.name[..f.name_len as usize] == e.name[..e.name_len as usize])
            );
        }
    }
    match (m.schema_version, &m.ipc_peers) {
        (MANIFEST_SCHEMA_VERSION, Some(peers)) => {
            assert!(peers.len() <= MAX_IPC_PEERS);
            for (i, p) in peers.iter().enumerate() {
                text(&p.name, p.name_len, MAX_ENDPOINT_NAME_LEN);
                assert!(peers[..i]
                    .iter()
                    .all(|q| q.name[..q.name_len as usize] != p.name[..p.name_len as usize]));
            }
        }
        (MANIFEST_SCHEMA_V3, None) => {}
        (v, peers) => panic!("schema {v} with peers {:?}", peers.is_some()),
    }
    for s in &m.publisher_signatures {
        assert_eq!(s.sig_len as usize, sig_len(s.algorithm));
    }
}

/// The signed region and the signature trailer the signer writes from what
/// the kernel read.
fn written(m: &CapsuleManifest) -> (Vec<u8>, Vec<u8>) {
    let inputs = wire::CapsuleManifestInputs {
        nonos_id_cert_id: m.nonos_id_cert_id,
        namespace: text(&m.namespace, m.namespace_len, MAX_NAMESPACE_LEN),
        version: wire::VersionInput {
            major: m.version.major,
            minor: m.version.minor,
            patch: m.version.patch,
        },
        target_triple: text(&m.target_triple, m.target_triple_len, MAX_TARGET_TRIPLE_LEN),
        payload_hash: m.payload_hash,
        required_caps: m.required_caps,
        optional_caps: m.optional_caps,
        endpoints: m
            .endpoints
            .iter()
            .map(|e| wire::EndpointInput {
                kind: match e.kind {
                    EndpointKind::Service => wire::EndpointKind::Service,
                    EndpointKind::Reply => wire::EndpointKind::Reply,
                },
                port: e.port,
                name: text(&e.name, e.name_len, MAX_ENDPOINT_NAME_LEN),
            })
            .collect(),
        ipc_peers: m
            .ipc_peers
            .iter()
            .flatten()
            .map(|p| text(&p.name, p.name_len, MAX_ENDPOINT_NAME_LEN))
            .collect(),
    };
    let sigs: Vec<wire::PublisherSignatureInput> = m
        .publisher_signatures
        .iter()
        .map(|s| wire::PublisherSignatureInput {
            alg: AlgId::from_u8(s.algorithm as u8).expect("an algorithm the kernel took"),
            key_id: s.key_id,
            sig: s.sig[..s.sig_len as usize].to_vec(),
        })
        .collect();
    let region =
        wire::encode_signed_region(&inputs).expect("the signer writes what the kernel took");
    let trailer =
        wire::assemble(&[], &sigs).expect("the signer writes the signatures the kernel took");
    (region, trailer)
}

/// The bytes the signer writes for `data`, what the kernel read of it: the
/// same, but that a v3 manifest comes back as the current schema.
fn same(m: &CapsuleManifest, data: &[u8]) -> bool {
    let (region, trailer) = written(m);
    let Some(body) = data.len().checked_sub(trailer.len()).map(|n| &data[..n]) else {
        return false;
    };
    if &data[body.len()..] != trailer.as_slice() {
        return false;
    }
    match m.schema_version {
        MANIFEST_SCHEMA_VERSION => region == body,
        _ => {
            let mut v3 = MANIFEST_SCHEMA_VERSION.to_be_bytes().to_vec();
            v3.extend_from_slice(&body[2..]);
            v3.push(0);
            body[..2] == MANIFEST_SCHEMA_V3.to_be_bytes() && region == v3
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let kernel = decode(data);
    let signer = decode_manifest(data).is_ok();
    assert!(
        kernel.is_ok() == signer,
        "kernel accepts: {}, signer accepts: {signer}",
        kernel.is_ok()
    );
    if let Ok(m) = kernel {
        bounds(&m);
        assert!(same(&m, data), "the signer writes other bytes from what the kernel read");
    }
});
