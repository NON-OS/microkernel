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

//! Any bytes as a NONOS-ID certificate: the kernel's decoder never panics, and
//! it accepts exactly what the host signer's decoder accepts. A certificate it
//! accepts holds to every bound of the format: one to eight namespace globs,
//! each 1 to its limit and UTF-8, metadata to its limit and UTF-8, a validity
//! window that starts after zero and ends after it starts, one to four
//! publisher keys with no more than two of one algorithm, one to four trust
//! anchor signatures, each key and signature of its algorithm's length. And
//! the signer, given what the kernel read, writes the same bytes back, so the
//! kernel reads every field and no byte it did not account for.

#![no_main]

use admission_proofs::crypto::asymmetric::alg_id::{pubkey_len, sig_len};
use admission_proofs::nonos_id_cert::decode::decode;
use admission_proofs::nonos_id_cert::schema::{
    NonosIdCertificate, ID_CERT_SCHEMA_VERSION, MAX_KEYS_PER_ALG, MAX_METADATA_LEN,
    MAX_NAMESPACE_GLOBS, MAX_NAMESPACE_GLOB_LEN, MAX_PUBLISHER_KEYS, MAX_TRUST_ANCHOR_SIGNATURES,
};
use libfuzzer_sys::fuzz_target;
use nonos_capsule_sign::algs::AlgId;
use nonos_capsule_sign::verify::decode::decode_cert;
use nonos_capsule_sign::wire::nonos_id_cert as wire;

fn text(bytes: &[u8], len: usize, min: usize, max: usize) -> String {
    assert!((min..=max).contains(&len), "a length of {len} outside {min}..={max}");
    String::from_utf8(bytes[..len].to_vec()).expect("text the kernel took is UTF-8")
}

fn alg(a: admission_proofs::crypto::asymmetric::alg_id::AlgId) -> AlgId {
    AlgId::from_u8(a as u8).expect("an algorithm the kernel took")
}

fn bounds(c: &NonosIdCertificate) {
    assert_eq!(c.schema_version, ID_CERT_SCHEMA_VERSION);
    assert!((1..=MAX_NAMESPACE_GLOBS).contains(&c.namespace_globs.len()));
    assert!(
        c.valid_from_ms != 0 && c.valid_until_ms > c.valid_from_ms,
        "a window that never opens"
    );
    assert!((1..=MAX_PUBLISHER_KEYS).contains(&c.publisher_keys.len()));
    for k in &c.publisher_keys {
        assert_eq!(k.pubkey_len as usize, pubkey_len(k.algorithm));
        assert!(
            c.publisher_keys.iter().filter(|j| j.algorithm == k.algorithm).count()
                <= MAX_KEYS_PER_ALG
        );
    }
    assert!((1..=MAX_TRUST_ANCHOR_SIGNATURES).contains(&c.trust_anchor_signatures.len()));
    for s in &c.trust_anchor_signatures {
        assert_eq!(s.sig_len as usize, sig_len(s.algorithm));
    }
}

/// The certificate the signer writes from what the kernel read.
fn written(c: &NonosIdCertificate) -> Vec<u8> {
    let inputs = wire::NonosIdCertInputs {
        cert_serial: c.cert_serial,
        nonos_id: c.nonos_id,
        namespace_globs: c
            .namespace_globs
            .iter()
            .map(|g| text(&g.bytes, g.len as usize, 1, MAX_NAMESPACE_GLOB_LEN))
            .collect(),
        allowed_caps_ceiling: c.allowed_caps_ceiling,
        metadata: text(&c.metadata, c.metadata_len as usize, 0, MAX_METADATA_LEN),
        valid_from_ms: c.valid_from_ms,
        valid_until_ms: c.valid_until_ms,
        trust_anchor_epoch: c.trust_anchor_epoch,
        publisher_keys: c
            .publisher_keys
            .iter()
            .map(|k| wire::PublisherKeyInput {
                alg: alg(k.algorithm),
                key_id: k.key_id,
                pubkey: k.pubkey_bytes().to_vec(),
            })
            .collect(),
    };
    let sigs: Vec<wire::TrustAnchorSignatureInput> = c
        .trust_anchor_signatures
        .iter()
        .map(|s| wire::TrustAnchorSignatureInput {
            alg: alg(s.algorithm),
            sig: s.sig_bytes().to_vec(),
        })
        .collect();
    let region =
        wire::encode_signed_region(&inputs).expect("the signer writes what the kernel took");
    wire::assemble(&region, &sigs).expect("the signer writes the signatures the kernel took")
}

fuzz_target!(|data: &[u8]| {
    let kernel = decode(data);
    let signer = decode_cert(data).is_ok();
    assert!(
        kernel.is_ok() == signer,
        "kernel accepts: {}, signer accepts: {signer}",
        kernel.is_ok()
    );
    if let Ok(c) = kernel {
        bounds(&c);
        assert!(written(&c) == data, "the signer writes other bytes from what the kernel read");
    }
});
