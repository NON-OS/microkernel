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

//! The refusals a genuine signature cannot reach on recorded evidence (a
//! VCEK that signed the report but names another chip or TCB), shown on
//! `judge`, which `check` calls once the signature has verified.

use crate::snp_vectors::*;
use nsh_cvm::snp::fields::{chip_matches, guest_policy_ok, judge, tcb_matches};
use nsh_cvm::snp::{report, KeyKind, Product, SnpRefusal as R};
use nsh_cvm::x509::parse;

fn judged(bytes: &[u8], product: Product, kind: KeyKind) -> Option<R> {
    let cert = parse(MILAN_A_VCEK).unwrap();
    let rep = report::parse(bytes).unwrap();
    let m = [measurement(MILAN_A)];
    judge(product, kind, &cert.ext, &rep, &report_data(MILAN_A), &policy_for(&m, &ALL)).err()
}

fn changed(at: usize, v: u8) -> Vec<u8> {
    let mut r = MILAN_A.to_vec();
    r[at] = v;
    r
}

#[test]
fn chip_id() {
    assert_eq!(judged(MILAN_A, Product::Milan, KeyKind::Vcek), None);
    assert_eq!(judged(&changed(0x1a0 + 63, 1), Product::Milan, KeyKind::Vcek), Some(R::ChipId));
    assert_eq!(judged(MILAN_A, Product::Turin, KeyKind::Vcek), Some(R::ChipId));
    // A VLEK names no chip: the chip id is not compared.
    assert_eq!(judged(&changed(0x1a0, 0), Product::Milan, KeyKind::Vlek), None);
}

#[test]
fn turin_names_eight_bytes_of_the_chip_and_the_rest_are_zero() {
    let turin = parse(TURIN_VCEK).unwrap();
    let hwid = turin.ext.hwid.unwrap();
    assert_eq!(hwid.len(), 8);
    let mut chip = [0u8; 64];
    chip[..8].copy_from_slice(hwid);
    assert!(chip_matches(Product::Turin, &turin.ext, &chip));
    chip[8] = 1;
    assert!(!chip_matches(Product::Turin, &turin.ext, &chip));
}

#[test]
fn tcb_mismatch() {
    let mut r = MILAN_A.to_vec();
    r[0x180 + 6] = 9;
    assert_eq!(judged(&r, Product::Milan, KeyKind::Vcek), Some(R::TcbMismatch));
    let mut r = MILAN_A.to_vec();
    r[0x180 + 2] = 1;
    assert_eq!(judged(&r, Product::Milan, KeyKind::Vcek), Some(R::TcbMismatch));
}

#[test]
fn turins_tcb_carries_the_fmc_and_milans_does_not() {
    let turin = parse(TURIN_VCEK).unwrap();
    let s = turin.ext.spl;
    let v = u64::from_le_bytes([
        s.fmc.unwrap(),
        s.boot_loader.unwrap(),
        s.tee.unwrap(),
        s.snp.unwrap(),
        0,
        0,
        0,
        s.microcode.unwrap(),
    ]);
    assert!(tcb_matches(Product::Turin, &turin.ext, v).is_some());
    assert!(tcb_matches(Product::Milan, &turin.ext, v).is_none());
    let milan = parse(MILAN_A_VCEK).unwrap();
    assert!(tcb_matches(Product::Turin, &milan.ext, 0x7308_0000_0000_0003).is_none());
    assert!(tcb_matches(Product::Milan, &milan.ext, 0x7308_0000_0000_0003).is_some());
}

#[test]
fn guest_policy() {
    assert!(guest_policy_ok(0x3_0000));
    assert!(!guest_policy_ok(0x3_0000 | report::POLICY_DEBUG));
    assert!(!guest_policy_ok(0x3_0000 | report::POLICY_MIGRATE_MA));
    assert!(!guest_policy_ok(0x1_0000));
    assert_eq!(
        judged(&changed(0x08 + 2, 0x0b), Product::Milan, KeyKind::Vcek),
        Some(R::GuestPolicy)
    );
}
