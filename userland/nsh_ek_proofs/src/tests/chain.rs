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

//! The EK chain: the pinned roots are well formed and sign themselves,
//! genuine Infineon manufacturing CAs chain to them, and an EK certificate
//! is accepted only for its own EK, through a root held.

use nsh_cvm::x509::parse;
use nsh_ek::{check_ek, EkPublic, EkRefusal, Root, ROOTS};

const RSA_MFR: &[u8] = include_bytes!("../../vectors/infineon-rsa-mfr-035.der");
const ECC_MFR: &[u8] = include_bytes!("../../vectors/infineon-ecc-mfr-035.der");
const EK_CERT: &[u8] = include_bytes!("../../vectors/swtpm-ek-rsa.der");
const EK_PUBLIC: &[u8] = include_bytes!("../../vectors/swtpm-ek-rsa.public");
const LOCAL_CA: &[u8] = include_bytes!("../../vectors/swtpm-localca.der");

#[test]
fn each_pinned_root_signs_itself() {
    for r in ROOTS {
        let c = parse(r.der).unwrap_or_else(|| panic!("{} parses", r.name));
        assert!(c.signed_by(&c), "{}", r.name);
    }
}

#[test]
fn genuine_infineon_manufacturing_cas_chain_to_their_roots_alone() {
    let (rsa_root, ecc_root) = (parse(ROOTS[0].der).unwrap(), parse(ROOTS[1].der).unwrap());
    let (rsa, ecc) = (parse(RSA_MFR).unwrap(), parse(ECC_MFR).unwrap());
    assert!(rsa.signed_by(&rsa_root), "RSA manufacturing CA under the RSA root");
    assert!(ecc.signed_by(&ecc_root), "ECC manufacturing CA under the ECC root");
    assert!(!rsa.signed_by(&ecc_root) && !ecc.signed_by(&rsa_root));
    let amd = parse(ROOTS[2].der).unwrap();
    assert!(!rsa.signed_by(&amd) && !ecc.signed_by(&amd));
}

#[test]
fn an_ek_certificate_passes_for_its_own_ek_through_a_root_held() {
    let ek = EkPublic::parse(EK_PUBLIC).expect("an L-1 EK");
    let test_root = [Root { name: "swtpm-localca", der: LOCAL_CA }];
    assert_eq!(check_ek(EK_CERT, &[], &ek, &test_root), Ok("swtpm-localca"));
    // The vendor roots do not know this CA.
    assert_eq!(check_ek(EK_CERT, &[RSA_MFR, ECC_MFR], &ek, &ROOTS), Err(EkRefusal::Chain));
    // Another EK: one modulus byte changed.
    let EkPublic::Rsa(mut n) = ek.clone() else { panic!("rsa") };
    n[100] ^= 1;
    assert_eq!(check_ek(EK_CERT, &[], &EkPublic::Rsa(n), &test_root), Err(EkRefusal::Key));
    assert_eq!(check_ek(&EK_CERT[1..], &[], &ek, &test_root), Err(EkRefusal::Cert));
    assert_eq!(check_ek(EK_CERT, &[b"junk"], &ek, &test_root), Err(EkRefusal::Cert));
    let mut forged = EK_CERT.to_vec();
    let at = forged.len() - 9;
    forged[at] ^= 1;
    assert_eq!(check_ek(&forged, &[], &ek, &test_root), Err(EkRefusal::Chain));
}

#[test]
fn the_ek_area_is_exactly_an_l1_or_l2_template() {
    assert!(EkPublic::parse(EK_PUBLIC).is_some());
    // The type, the name algorithm, the attributes, the policy, the
    // symmetric definition, the exponent and the unique size.
    for at in [2, 4, 9, 40, 47, 57, 59] {
        let mut bent = EK_PUBLIC.to_vec();
        bent[at] ^= 1;
        assert_eq!(EkPublic::parse(&bent), None, "byte {at}");
    }
    assert_eq!(EkPublic::parse(&EK_PUBLIC[..EK_PUBLIC.len() - 1]), None);
    assert_eq!(EkPublic::parse(&[EK_PUBLIC, &[0]].concat()), None);
}
