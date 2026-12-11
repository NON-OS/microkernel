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

//! Both recorded reports pass, and the verdict says what they are.

use crate::snp_vectors::*;
use nsh_cvm::snp::{check, KeyKind, Product, Tcb};

#[test]
fn milan_a_passes_as_a_milan_vcek_report() {
    let m = [measurement(MILAN_A)];
    let v =
        check(MILAN_A, MILAN_A_VCEK, &report_data(MILAN_A), &policy_for(&m, &ALL)).expect("passes");
    assert_eq!(v.product, Product::Milan);
    assert_eq!(v.key, KeyKind::Vcek);
    assert_eq!(v.tcb, MILAN_TCB);
    assert_eq!(v.release, 0);
    assert_eq!(&v.chip_id[..8], &[0xd4, 0x95, 0x54, 0xec, 0x71, 0x7f, 0x4e, 0x5b]);
}

#[test]
fn milan_b_passes_with_the_vcek_amd_issued_for_its_chip() {
    let m = [measurement(MILAN_A), measurement(MILAN_B)];
    let v =
        check(MILAN_B, MILAN_B_VCEK, &report_data(MILAN_B), &policy_for(&m, &ALL)).expect("passes");
    assert_eq!((v.product, v.key, v.tcb, v.release), (Product::Milan, KeyKind::Vcek, MILAN_TCB, 1));
}

#[test]
fn a_policy_of_milan_alone_at_exactly_the_reported_tcb_passes() {
    let m = [measurement(MILAN_A)];
    let only = [(Product::Milan, MILAN_TCB)];
    assert!(check(MILAN_A, MILAN_A_VCEK, &report_data(MILAN_A), &policy_for(&m, &only)).is_ok());
}

#[test]
fn the_guest_svn_minimum_is_met_by_the_reports_own() {
    let m = [measurement(MILAN_B)];
    let mut p = policy_for(&m, &ALL);
    p.min_guest_svn = 2;
    assert!(check(MILAN_B, MILAN_B_VCEK, &report_data(MILAN_B), &p).is_ok());
}

#[test]
fn the_lowest_tcb_is_accepted_component_by_component() {
    let low = Tcb { fmc: 0, boot_loader: 3, tee: 0, snp: 8, microcode: 114 };
    assert!(MILAN_TCB.at_least(&low));
    assert!(!low.at_least(&MILAN_TCB));
}

#[test]
fn report_data_is_the_labelled_digest_of_the_challenge() {
    use nsh_cvm::snp::bind::report_data;
    let zero = report_data(&[0u8; 32]);
    assert_ne!(zero, report_data(&[1u8; 32]));
    // SHA-512("nsh/1 snp report\0" || 32 zero bytes), computed independently.
    assert_eq!(&zero[..8], &EXPECTED_ZERO_PREFIX);
}

const EXPECTED_ZERO_PREFIX: [u8; 8] = [0x04, 0x3f, 0x03, 0xf1, 0x1c, 0xaf, 0xef, 0xd6];
