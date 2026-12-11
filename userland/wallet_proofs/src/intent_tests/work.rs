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

/* The work calls the wallet sends (kinds 21 and 27): read back strictly,
 * reviewed whole, and judged landed only from the full answer of the view. */

use super::fixture::{at, n, K};
use super::kinds::{every, work_listing, work_registration};
use crate::intent::{decode, encode, landed, review_rows, Publisher, MAX_PROOF, MAX_QUOTE};

fn nox(v: u128) -> String {
    format!("{v}")
}

fn addr(a: [u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(&a);
    w
}

fn list() -> Publisher {
    every().into_iter().find(|p| p.kind() == 21).unwrap()
}

fn register() -> Publisher {
    every().into_iter().find(|p| p.kind() == 27).unwrap()
}

#[test]
fn a_listing_lands_only_active_and_as_signed() {
    let mut answer = vec![[0x44; 32]];
    answer.extend(work_listing().words());
    answer.extend([n(1), n(1), n(0)]);
    assert!(landed(&list(), &answer));
    answer[10] = n(0);
    assert!(!landed(&list(), &answer), "delisted");
    answer[10] = n(1);
    answer[0] = [0x45; 32];
    assert!(!landed(&list(), &answer), "another machine's");
    assert!(!landed(&list(), &answer[..12]), "a short answer");
}

#[test]
fn a_registration_lands_active_with_its_key_and_bond() {
    let r = work_registration();
    let mut answer = vec![addr(r.operator), n(1), n(1), n(1), n(0), addr(r.owner)];
    answer.extend([r.ak_x, r.ak_y, r.release, n(1_000), n(0), n(0)]);
    assert!(landed(&register(), &answer));
    answer[3] = n(2);
    assert!(!landed(&register(), &answer), "exiting is not landed");
    answer[3] = n(1);
    answer[6] = [0; 32];
    assert!(!landed(&register(), &answer), "another attestation key");
    answer[6] = r.ak_x;
    answer[9] = n(999);
    assert!(!landed(&register(), &answer), "less bond than sent");
}

#[test]
fn a_work_call_reads_back_only_in_the_wallets_own_encoding() {
    let cd = encode(&list(), at).unwrap();
    assert_eq!(decode(21, &cd, at), Some(list()));
    let mut short_sig = cd.clone();
    short_sig[4 + 17 * 32 + 31] = 64;
    assert_eq!(decode(21, &short_sig, at), None, "a 64-byte signature");
    let mut dirty = cd.clone();
    dirty[4 + 31 - 1] = 1;
    assert_eq!(decode(21, &dirty, at), None, "a kind word above uint8");
    let rd = encode(&register(), at).unwrap();
    assert_eq!(decode(27, &rd, at), Some(register()));
    assert_eq!(decode(27, &cd, at), None, "a listing is no registration");
    assert_eq!(&rd[..4], &[0x27, 0xca, 0x3f, 0x77], "registerBound, the kernel's quote");
    let mut not_bool = rd.clone();
    not_bool[4 + 9 * 32 + 31] = 2;
    assert_eq!(decode(27, &not_bool, at), None, "an enforcing word that is no bool");
}

#[test]
fn oversized_evidence_or_a_zero_bond_is_never_built() {
    let Publisher::Register { registration, posture, sig_r, sig_s, .. } = register() else {
        unreachable!()
    };
    let with = |quote: Vec<u8>, enrol_proof: Vec<[u8; 32]>, amount| Publisher::Register {
        registration,
        posture,
        quote,
        sig_r,
        sig_s,
        enrol_proof,
        amount,
    };
    assert!(encode(&with(vec![1; MAX_QUOTE], vec![[2; 32]; MAX_PROOF], 1), at).is_some());
    assert_eq!(encode(&with(vec![1; MAX_QUOTE + 1], vec![], 1), at), None);
    assert_eq!(encode(&with(vec![1], vec![[2; 32]; MAX_PROOF + 1], 1), at), None);
    assert_eq!(encode(&with(vec![1], vec![], 0), at), None);
}

#[test]
fn the_review_names_what_the_contract_will_act_on() {
    let rows = review_rows(&list(), &K, &at, nox);
    let get =
        |rows: &Vec<(&str, String)>, k: &str| rows.iter().find(|r| r.0 == k).unwrap().1.clone();
    assert_eq!(get(&rows, "action"), "list a skill pack on the market");
    assert_eq!(get(&rows, "price"), "25 NOX, paid once");
    assert_eq!(get(&rows, "bond locked behind it"), "100 NOX");
    let rows = review_rows(&register(), &K, &at, nox);
    assert!(get(&rows, "bond").starts_with("1000 NOX, withdrawable 21 days"));
    assert_eq!(get(&rows, "TPM evidence"), "a 145-byte quote, 2 proof steps");
    let iommu = "enforcing, 0 unconfined mappings, 3 devices reaching all memory";
    assert_eq!(get(&rows, "IOMMU"), iommu);
}
