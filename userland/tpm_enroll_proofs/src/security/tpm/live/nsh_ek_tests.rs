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

//! The registrar of nsh/1 enrolment, nsh_ek, makes the credential in Rust
//! to the EK public area the kernel returns and the kernel AK name; the
//! kernel activates it on the TPM and gets the secret back, for an RSA and
//! an ECC EK. Made for another name, it does not activate.

use super::steps::{activate, load_test_ak};
use super::swtpm::Swtpm;
use crate::security::tpm::enroll::ek_calls::derive_ek_public as ek_public;
use crate::security::tpm::enroll::EkKind;

fn made(kind: EkKind, name: &[u8], secret: &[u8], random: u8) -> nsh_ek::Credential {
    let ek = ek_public(kind).expect("ek public");
    let ek = nsh_ek::EkPublic::parse(&ek.area).expect("an L-1 or L-2 EK");
    (random..=255).find_map(|r| nsh_ek::make_credential(&ek, name, secret, &[r; 64])).expect("made")
}

fn round_trip(kind: EkKind, test: &str) {
    let Some(_t) = Swtpm::start(test) else { return };
    let (ak, ak_pub) = load_test_ak();
    let secret = *b"nsh_ek made this credential.....";
    let c = made(kind, &ak_pub.name, &secret, 5);
    let got = activate(ak, kind, &c.blob, &c.secret).expect("activation");
    assert_eq!(got.as_bytes(), &secret[..]);
}

#[test]
fn nsh_ek_credential_activates_on_an_rsa_ek() {
    round_trip(EkKind::Rsa2048, "nsh_ek_credential_activates_on_an_rsa_ek");
}

#[test]
fn nsh_ek_credential_activates_on_an_ecc_ek() {
    round_trip(EkKind::EccP256, "nsh_ek_credential_activates_on_an_ecc_ek");
}

#[test]
fn nsh_ek_credential_for_another_name_does_not_activate() {
    let test = "nsh_ek_credential_for_another_name_does_not_activate";
    let Some(_t) = Swtpm::start(test) else { return };
    let (ak, ak_pub) = load_test_ak();
    let mut other = ak_pub.name;
    other[33] ^= 1;
    let c = made(EkKind::Rsa2048, &other, &[7; 32], 9);
    assert!(activate(ak, EkKind::Rsa2048, &c.blob, &c.secret).is_err());
}
