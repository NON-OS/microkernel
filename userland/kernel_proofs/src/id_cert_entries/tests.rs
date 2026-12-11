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

//! Exhaustive over every entry list the decoder admits: one to four entries,
//! each one of the four algorithm ids. A list passes exactly when every
//! entry is the one verify checks for its algorithm, the first with it, and
//! that algorithm is required; so no entry carries bytes nothing checked.

use super::entries::all_checked;

const ED25519: u8 = 0x01;
const MLDSA44: u8 = 0x02;
const MLDSA65: u8 = 0x03;
const MLDSA87: u8 = 0x04;
const ALGS: [u8; 4] = [ED25519, MLDSA44, MLDSA65, MLDSA87];
const PRODUCTION: [u8; 2] = [ED25519, MLDSA65];
const VERIFY: &str = include_str!("../../../../src/security/nonos_id_cert/verify/mod.rs");

fn lists(len: usize) -> Vec<Vec<u8>> {
    (0..ALGS.len().pow(len as u32))
        .map(|mut n| (0..len).map(|_| { let a = ALGS[n % 4]; n /= 4; a }).collect())
        .collect()
}

fn every_entry_is_checked(list: &[u8], required: &[u8]) -> bool {
    list.iter().enumerate().all(|(i, a)| required.contains(a) && list.iter().position(|b| b == a) == Some(i))
}

#[test]
fn every_admitted_list_passes_only_when_each_entry_is_checked() {
    let requireds: [&[u8]; 3] = [&PRODUCTION, &[ED25519], &ALGS];
    for required in requireds {
        for len in 1..=4 {
            for list in lists(len) {
                assert_eq!(all_checked(&list, required), every_entry_is_checked(&list, required), "{list:?}");
            }
        }
    }
}

#[test]
fn the_audit_tails_are_refused_and_the_sealed_shape_passes() {
    assert!(all_checked(&[ED25519, MLDSA65], &PRODUCTION));
    assert!(all_checked(&[MLDSA65, ED25519], &PRODUCTION));
    assert!(!all_checked(&[ED25519, MLDSA65, ED25519], &PRODUCTION));
    assert!(!all_checked(&[ED25519, MLDSA65, MLDSA87], &PRODUCTION));
    assert!(!all_checked(&[ED25519, MLDSA65, MLDSA65, MLDSA44], &PRODUCTION));
}

#[test]
fn verify_refuses_an_unchecked_entry_before_any_signature() {
    let rule = VERIFY.find("if !entries::all_checked(&algs, sig_policy.required)").expect("the rule");
    let sigs = VERIFY.find("dispatch::run(alg, &cert, signed, policy, now_ms)?;").expect("the signatures");
    assert!(rule < sigs);
}
