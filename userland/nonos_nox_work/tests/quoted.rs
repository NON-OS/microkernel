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
//! The register arguments of the machine bond from the fields of an attest document.

use nonos_nox_work::{signature_rs, BondPosture, DocFields, Quoted};

fn tpmt(r: &[u8], s: &[u8]) -> Vec<u8> {
    let mut out = vec![0x00, 0x18, 0x00, 0x0B];
    for x in [r, s] {
        out.extend_from_slice(&(x.len() as u16).to_be_bytes());
        out.extend_from_slice(x);
    }
    out
}

fn posture() -> BondPosture {
    let (dma_vendor, dma_enforcing, unconfined_grants, identity_devices) = (1, true, 0, 2);
    BondPosture {
        registry_root: [0x77; 32],
        release_set: [0x78; 32],
        dma_vendor,
        dma_enforcing,
        unconfined_grants,
        identity_devices,
    }
}

#[test]
fn an_ecdsa_sha256_signature_gives_r_and_s_left_padded() {
    let (r, s) = signature_rs(&tpmt(&[0x11; 32], &[0x22; 31])).unwrap();
    assert_eq!(r, [0x11; 32]);
    assert_eq!((s[0], &s[1..]), (0, &[0x22u8; 31][..]), "a short s is padded on the left");
}

#[test]
fn any_other_signature_is_refused() {
    let good = tpmt(&[1; 32], &[2; 32]);
    let mut rsa = good.clone();
    rsa[1] = 0x14;
    let mut sha1 = good.clone();
    sha1[3] = 0x04;
    let long = tpmt(&[1; 33], &[2; 32]);
    let empty = tpmt(&[], &[2; 32]);
    let trailing = [&good[..], &[0]].concat();
    for (bad, why) in [(&rsa, "RSASSA"), (&sha1, "SHA-1"), (&long, "33 bytes"), (&empty, "empty r")]
    {
        assert_eq!(signature_rs(bad), None, "{why}");
    }
    assert_eq!(signature_rs(&trailing), None, "a byte after s");
    assert_eq!(signature_rs(&good[..good.len() - 1]), None, "cut short");
}

#[test]
fn the_document_fields_become_register_bounds_arguments() {
    let mut ak = [0u8; 64];
    ak[..32].fill(0xaa);
    ak[32..].fill(0xbb);
    let sig = tpmt(&[3; 32], &[4; 32]);
    let d = DocFields {
        attest: &[0xff, 0x54, 0x43, 0x47],
        signature: &sig,
        ak_public: &ak,
        posture: posture(),
    };
    let q = Quoted::of(&d).unwrap();
    assert_eq!((q.ak_x, q.ak_y), ([0xaa; 32], [0xbb; 32]));
    assert_eq!((q.sig_r, q.sig_s), ([3; 32], [4; 32]));
    assert_eq!((q.quote.as_slice(), q.posture), (&[0xff, 0x54, 0x43, 0x47][..], posture()));
    assert_eq!(Quoted::of(&DocFields { attest: &[], ..d }), None, "no quote");
}
