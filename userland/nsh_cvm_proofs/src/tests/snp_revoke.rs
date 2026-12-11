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

//! Revocation of an SEV-SNP chain: the real AMD lists admit the recorded
//! reports at a time they cover and refuse them outside it; a list that is
//! missing, of another generation or altered is no list; and a list signed
//! by the root that names the intermediate or the endorsement key refuses
//! it (a test root made with OpenSSL, vectors/snp/SOURCES.md).

use crate::snp_vectors::*;
use nsh_cvm::snp::{check, revocation, Product, SnpRefusal as R, Tcb};
use nsh_cvm::x509::parse;

fn milan_a(crls: &[&[u8]], now: u64) -> Result<(), R> {
    let m = [measurement(MILAN_A)];
    let mut p = policy_for(&m, &ALL);
    (p.crls, p.now) = (crls, now);
    check(MILAN_A, MILAN_A_VCEK, &report_data(MILAN_A), &p).map(|_| ())
}

#[test]
fn the_amd_lists_admit_a_report_only_inside_their_time() {
    assert_eq!(milan_a(&CRLS, NOW), Ok(()));
    assert_eq!(milan_a(&CRLS, NEXT_UPDATE - 1), Ok(()));
    assert_eq!(milan_a(&CRLS, NEXT_UPDATE), Err(R::Revocation));
    assert_eq!(milan_a(&CRLS, 1_795_492_563), Err(R::Revocation), "a second before thisUpdate");
}

#[test]
fn no_list_another_generation_or_an_altered_list_is_no_list() {
    assert_eq!(milan_a(&[], NOW), Err(R::Revocation));
    assert_eq!(milan_a(&CRLS[1..], NOW), Err(R::Revocation));
    let mut bent = CRLS[0].to_vec();
    let at = bent.len() - 9;
    bent[at] ^= 1;
    assert_eq!(milan_a(&[&bent], NOW), Err(R::Revocation));
    let mut early = CRLS[0].to_vec();
    early[40] ^= 1;
    assert_eq!(milan_a(&[&early, CRLS[0]], NOW), Ok(()), "an altered list beside a good one");
}

#[test]
fn milan_b_is_admitted_under_its_generation_alone() {
    let m = [measurement(MILAN_B)];
    let only: [(Product, Tcb); 1] = [ALL[0]];
    let p = policy_for(&m, &only);
    assert!(check(MILAN_B, MILAN_B_VCEK, &report_data(MILAN_B), &p).is_ok());
}

const ARK: &[u8] = include_bytes!("../../vectors/snp/crl/test/ark.der");
const ASK: &[u8] = include_bytes!("../../vectors/snp/crl/test/ask.der");
const VCEK: &[u8] = include_bytes!("../../vectors/snp/crl/test/vcek.der");
const NONE: &[u8] = include_bytes!("../../vectors/snp/crl/test/revokes-none.crl");
const BY_ASK: &[u8] = include_bytes!("../../vectors/snp/crl/test/revokes-ask.crl");
const BY_VCEK: &[u8] = include_bytes!("../../vectors/snp/crl/test/revokes-vcek.crl");
/// 2026-12-09 00:00:00 UTC, inside the test lists: 2026-12-01 to 2027-01-01.
const TEST_NOW: u64 = 1_796_774_400;

fn judged(crls: &[&[u8]], now: u64) -> Result<(), R> {
    let (ark, ask, vcek) = (parse(ARK).unwrap(), parse(ASK).unwrap(), parse(VCEK).unwrap());
    revocation(crls, now, &ark, &ask, &vcek)
}

#[test]
fn a_list_naming_the_intermediate_or_the_key_refuses_it() {
    assert_eq!(judged(&[NONE], TEST_NOW), Ok(()));
    assert_eq!(judged(&[BY_ASK], TEST_NOW), Err(R::Revoked));
    assert_eq!(judged(&[BY_VCEK], TEST_NOW), Err(R::Revoked));
    assert_eq!(judged(&[NONE, BY_VCEK], TEST_NOW), Err(R::Revoked), "any current list");
    assert_eq!(judged(&[BY_ASK], 1_798_761_600), Err(R::Revocation), "out of its time");
    assert_eq!(judged(&CRLS, TEST_NOW), Err(R::Revocation), "lists of another root");
}
