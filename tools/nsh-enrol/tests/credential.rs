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

//! The registrar step: an EK whose certificate leads to the root held gets
//! a credential for the AK, and only the credential is accepted back; an EK
//! under no root held, another EK, an AK outside the kernel template, and
//! any other answer are refused. The EK vectors are those of
//! userland/nsh_ek_proofs/vectors/SOURCES.md.

use nsh_ek::{EkRefusal, Root};
use nsh_enrol::{activated, ak_public, credential, Ek, Error, EXPECT_LEN};

const EK_CERT: &[u8] = include_bytes!("../../../userland/nsh_ek_proofs/vectors/swtpm-ek-rsa.der");
const EK_AREA: &[u8] =
    include_bytes!("../../../userland/nsh_ek_proofs/vectors/swtpm-ek-rsa.public");
const LOCAL_CA: &[u8] = include_bytes!("../../../userland/nsh_ek_proofs/vectors/swtpm-localca.der");
const ROOT: [Root; 1] = [Root { name: "swtpm-localca", der: LOCAL_CA }];

/// A TPM2B_PUBLIC in the kernel AK template with the point (x, y).
fn ak_area(x: u8, y: u8) -> Vec<u8> {
    let shape = [0, 0x23, 0, 0x0b, 0, 5, 0, 0x72, 0, 0, 0, 0x10, 0, 0x18, 0, 0x0b, 0, 3, 0, 0x10];
    let tpmt = [&shape[..], &[0, 32], &[x; 32], &[0, 32], &[y; 32]].concat();
    [&(tpmt.len() as u16).to_be_bytes()[..], &tpmt].concat()
}

fn ek(roots: &[Root]) -> Ek<'_> {
    Ek { area: EK_AREA, cert: EK_CERT, cas: &[], roots }
}

#[test]
fn the_credential_is_made_and_only_it_is_accepted_back() {
    let cred = [0x5a; 32];
    let made = credential(&ek(&ROOT), &ak_area(1, 2), &cred, &[7; 64]).expect("made");
    assert_eq!((made.root, made.expect.len()), ("swtpm-localca", EXPECT_LEN));
    assert!(!made.blob.is_empty() && !made.secret.is_empty());
    let point = [[1u8; 32], [2u8; 32]].concat();
    assert_eq!(activated(&made.expect, &cred).map(|p| p.to_vec()), Ok(point));
    for wrong in [&[0x5b; 32][..], &[0x5a; 31], &[0x5a; 33], &[]] {
        assert_eq!(activated(&made.expect, wrong), Err(Error::Activation));
    }
    let mut bent = made.expect;
    bent[0] ^= 1;
    assert_eq!(activated(&bent, &cred), Err(Error::Value("expect file")));
}

#[test]
fn an_ek_under_no_root_held_or_another_ek_is_refused() {
    let ak = ak_area(1, 2);
    let r = credential(&ek(&nsh_ek::ROOTS), &ak, &[1; 32], &[7; 64]);
    assert_eq!(r.err(), Some(Error::Ek(EkRefusal::Chain)));
    let mut other = EK_AREA.to_vec();
    let at = other.len() - 9;
    other[at] ^= 1;
    let e = Ek { area: &other, ..ek(&ROOT) };
    assert_eq!(credential(&e, &ak, &[1; 32], &[7; 64]).err(), Some(Error::Ek(EkRefusal::Key)));
}

#[test]
fn an_ak_outside_the_kernel_template_is_refused() {
    let good = ak_area(3, 4);
    let name = ak_public(&good).expect("the template").name;
    assert_eq!(&name[..2], &[0, 0x0b]);
    assert_eq!(&name[2..], &nonos_hash::sha256(&good[2..]));
    for at in 2..22 {
        let mut bad = good.clone();
        bad[at] ^= 0x01;
        assert!(ak_public(&bad).is_err(), "byte {at}");
    }
    for cut in [0, 1, good.len() - 1] {
        assert!(ak_public(&good[..cut]).is_err(), "cut {cut}");
    }
    assert!(ak_public(&[&good[..], &[0]].concat()).is_err());
}
