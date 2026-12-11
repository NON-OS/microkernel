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

//! A vector put back into its chain. A certificate vector signs the
//! certificate under a trust anchor key, so its message and signature go
//! into the certificate and its key into the policy; a manifest vector signs
//! the manifest under a publisher key, so its key goes into the certificate.
//! The other files of the chain are the committed ones (nonos-data/trust).

use super::vectors::Vector;

const TRUST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/trust");

/// Bytes between an algorithm byte and its signature in a trailer: a
/// certificate entry is (alg, len u16, sig), a manifest entry names its key,
/// (alg, key id 16, len u16, sig).
const CERT_ALG_TO_SIG: usize = 3;
const MANIFEST_ALG_TO_SIG: usize = 19;

pub struct Chain {
    pub policy: Vec<u8>,
    pub cert: Vec<u8>,
    pub manifest: Option<Vec<u8>>,
    /// The first instant the committed certificate is valid.
    pub valid_from: Option<u64>,
}

pub fn rebuild(v: &Vector, real: &Vector) -> Chain {
    let (capsule, is_cert) = v.capsule();
    let read = |p: String| std::fs::read(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let mut policy = read(format!("{TRUST}/policy/nonos_trust_anchor.policy.bin"));
    let mut cert = read(format!("{TRUST}/capsules/{capsule}.nonos_id_cert.bin"));
    let valid_from =
        nonos_capsule_sign::verify::decode::decode_cert(&cert).ok().map(|c| c.valid_from_ms);
    let mut manifest = None;
    if is_cert {
        cert = place(&cert, v, real, CERT_ALG_TO_SIG);
        replace_once(&mut policy, &real.key, &v.key);
    } else {
        let bytes = read(format!("{TRUST}/capsules/{capsule}.manifest.bin"));
        manifest = Some(place(&bytes, v, real, MANIFEST_ALG_TO_SIG));
        replace_once(&mut cert, &real.key, &v.key);
    }
    Chain { policy, cert, manifest, valid_from }
}

/// The real vector a vector was made from: the same file and a key and a
/// signature of the same lengths, so the same signature slot.
pub fn origin<'a>(all: &'a [Vector], v: &Vector) -> &'a Vector {
    let same = |r: &&Vector| {
        r.expect
            && r.name == v.name
            && r.key.len() == v.key.len()
            && r.signature.len() == v.signature.len()
    };
    all.iter().find(same).expect("every vector comes from a real one")
}

/// The file with the vector message as its signed region and the vector
/// signature in the slot of the real one; a vector under the other scheme
/// keeps the bytes and names the other algorithm in that slot.
fn place(file: &[u8], v: &Vector, real: &Vector, alg_to_sig: usize) -> Vec<u8> {
    let region = real.message.len();
    assert_eq!(&file[..region], &real.message[..], "{}: the signed region", v.name);
    let mut trailer = file[region..].to_vec();
    let at = find_once(&trailer, &real.signature);
    trailer[at..at + v.signature.len()].copy_from_slice(&v.signature);
    if v.scheme != real.scheme {
        trailer[at - alg_to_sig] = if v.scheme == "ed25519" { 0x01 } else { 0x03 };
    }
    let mut out = v.message.clone();
    out.extend_from_slice(&trailer);
    out
}

fn replace_once(hay: &mut [u8], from: &[u8], to: &[u8]) {
    if from != to {
        let at = find_once(hay, from);
        hay[at..at + to.len()].copy_from_slice(to);
    }
}

fn find_once(hay: &[u8], needle: &[u8]) -> usize {
    let mut at = hay.windows(needle.len()).enumerate().filter(|(_, w)| *w == needle);
    let first = at.next().expect("present").0;
    assert!(at.next().is_none(), "present once");
    first
}
