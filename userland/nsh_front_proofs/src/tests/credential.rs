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

//! The credential step of nsh.attest against the registrar: the pair
//! `nsh-enrol credential` makes is activated once, the answer kept is the
//! one `nsh-enrol body` accepts, and a pair the TPM refuses, one not yet
//! whole, and a machine already enrolled are each left alone.

use std::cell::Cell;

use crate::credential::{Credential, Step};
use nsh_ek::Root;
use nsh_enrol::{activated, credential, Ek};

const EK_CERT: &[u8] = include_bytes!("../../../nsh_ek_proofs/vectors/swtpm-ek-rsa.der");
const EK_AREA: &[u8] = include_bytes!("../../../nsh_ek_proofs/vectors/swtpm-ek-rsa.public");
const LOCAL_CA: &[u8] = include_bytes!("../../../nsh_ek_proofs/vectors/swtpm-localca.der");
const ROOT: [Root; 1] = [Root { name: "swtpm-localca", der: LOCAL_CA }];
const CRED: [u8; 32] = [0x5a; 32];

/// A TPM2B_PUBLIC in the kernel AK template.
fn ak_area() -> Vec<u8> {
    let shape = [0, 0x23, 0, 0x0b, 0, 5, 0, 0x72, 0, 0, 0, 0x10, 0, 0x18, 0, 0x0b, 0, 3, 0, 0x10];
    let tpmt = [&shape[..], &[0, 32], &[1; 32], &[0, 32], &[2; 32]].concat();
    [&(tpmt.len() as u16).to_be_bytes()[..], &tpmt].concat()
}

#[test]
fn the_pair_the_registrar_made_is_answered_once_and_accepted_back() {
    let ek = Ek { area: EK_AREA, cert: EK_CERT, cas: &[], roots: &ROOT };
    let made = credential(&ek, &ak_area(), &CRED, &[7; 64]).expect("made");
    let pair = || Some((made.blob.clone(), made.secret.clone()));
    // ActivateCredential gives the credential back for this pair alone.
    let calls = Cell::new(0);
    let tpm = |b: &[u8], s: &[u8]| {
        calls.set(calls.get() + 1);
        if (b, s) == (&made.blob[..], &made.secret[..]) {
            Ok(CRED.to_vec())
        } else {
            Err(-1)
        }
    };
    let mut kept = Vec::new();
    let mut c = Credential::new();
    assert_eq!(c.step(None, tpm, |_| unreachable!()), Step::Waiting);
    assert_eq!(c.step(pair(), tpm, |_| false), Step::Unkept);
    assert_eq!(
        c.step(pair(), tpm, |a| {
            kept = a.to_vec();
            true
        }),
        Step::Answered
    );
    assert_eq!(activated(&made.expect, &kept).map(|p| p[..32] == [1; 32]), Ok(true));
    assert_eq!(c.step(pair(), tpm, |_| unreachable!()), Step::Waiting);
    assert_eq!(calls.get(), 2);
    let mut bent = made.secret.clone();
    bent[9] ^= 1;
    assert_eq!(
        c.step(Some((made.blob.clone(), bent.clone())), tpm, |_| unreachable!()),
        Step::Refused(-1)
    );
    assert_eq!(c.step(Some((made.blob.clone(), bent)), tpm, |_| unreachable!()), Step::Waiting);
    assert_eq!(c.step(pair(), tpm, |_| true), Step::Answered);
    assert_eq!(calls.get(), 4);
}

#[test]
fn an_enrolled_machine_looks_for_nothing_and_waits_for_ever() {
    let mut c = Credential::new();
    assert_eq!((c.wait(false), c.wait(true)), (1_000, 5_000));
    c.enrolled = true;
    let pair = Some((vec![1], vec![2]));
    assert_eq!(c.step(pair, |_, _| unreachable!(), |_| unreachable!()), Step::Waiting);
    assert_eq!((c.wait(false), c.wait(true)), (1_000, 0));
}
