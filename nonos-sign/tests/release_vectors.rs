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

//! Every vector of tests/vectors/release-0.9.4.json through the verifiers
//! the trust chain uses: the real 0.9.4 signatures accepted, every forgery
//! refused, and each real message the signed region of a committed file.

use nonos_capsule_sign::algs::ed25519::Ed25519;
use nonos_capsule_sign::algs::mldsa65::MlDsa65;
use nonos_capsule_sign::algs::traits::Verifier;

const VECTORS: &str = include_str!("vectors/release-0.9.4.json");

#[derive(Default)]
struct Vector {
    name: String,
    scheme: String,
    key: Vec<u8>,
    message: Vec<u8>,
    signature: Vec<u8>,
    expect: bool,
}

/// The release vectors as tests/vectors/extract.py writes them: one field
/// a line.
fn vectors() -> Vec<Vector> {
    group(false)
}

/// The ed25519_edge group, written after the release vectors.
fn edge() -> Vec<Vector> {
    group(true)
}

fn group(edge: bool) -> Vec<Vector> {
    let (mut out, mut v, mut in_edge) = (Vec::new(), None::<Vector>, false);
    for line in VECTORS.lines().map(str::trim) {
        in_edge |= line.starts_with("\"ed25519_edge\"");
        let Some((k, val)) = line.split_once("\": ") else {
            if line.starts_with('}') {
                if let Some(done) = v.take().filter(|d| !d.scheme.is_empty() && in_edge == edge) {
                    out.push(done);
                }
            }
            if line == "{" {
                v = Some(Vector::default());
            }
            continue;
        };
        let (Some(cur), key) = (v.as_mut(), k.trim_start_matches('"')) else { continue };
        let text = val.trim_end_matches(',').trim_matches('"');
        match key {
            "name" => cur.name = text.into(),
            "scheme" => cur.scheme = text.into(),
            "key" => cur.key = hex::decode(text).expect("key hex"),
            "message" => cur.message = hex::decode(text).expect("message hex"),
            "signature" => cur.signature = hex::decode(text).expect("signature hex"),
            "expect" => cur.expect = text == "true",
            _ => {}
        }
    }
    out
}

fn verifies(v: &Vector) -> bool {
    let r = match v.scheme.as_str() {
        "ed25519" => Ed25519::verify(&v.key, &v.message, &v.signature),
        "mldsa65" => MlDsa65::verify(&v.key, &v.message, &v.signature),
        other => panic!("unknown scheme {other}"),
    };
    r.unwrap_or(false)
}

#[test]
fn every_vector_has_the_verdict_it_names() {
    let all = vectors();
    assert_eq!(all.len(), 150, "vectors read");
    assert_eq!(all.iter().filter(|v| v.expect).count(), 12, "real signatures");
    for v in &all {
        assert_eq!(verifies(v), v.expect, "{} {}", v.name, v.scheme);
    }
}

#[test]
fn each_real_message_is_the_signed_region_of_a_committed_file() {
    let trust = concat!(env!("CARGO_MANIFEST_DIR"), "/../nonos-data/trust/capsules");
    for v in vectors().iter().filter(|v| v.expect) {
        let (capsule, kind) = v.name.split_once(' ').expect("name and kind");
        let file = match kind {
            "certificate" => format!("{trust}/{capsule}.nonos_id_cert.bin"),
            _ => format!("{trust}/{capsule}.manifest.bin"),
        };
        let bytes = std::fs::read(&file).expect("the committed file");
        assert!(bytes.len() > v.message.len(), "{file}: a trailer follows");
        assert_eq!(&bytes[..v.message.len()], &v.message[..], "{file}");
    }
}

#[test]
fn every_edge_vector_has_the_verdict_of_the_rule() {
    let all = edge();
    assert_eq!(all.len(), 33, "edge vectors read");
    let accepted: Vec<&str> = all.iter().filter(|v| v.expect).map(|v| v.name.as_str()).collect();
    assert_eq!(accepted, ["honest", "a_mixed_k0"]);
    for v in &all {
        assert_eq!(v.scheme, "ed25519", "{}", v.name);
        assert_eq!(verifies(v), v.expect, "{}", v.name);
    }
}
