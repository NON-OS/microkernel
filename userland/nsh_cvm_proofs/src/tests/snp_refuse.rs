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

//! Each refusal `check` reaches on recorded evidence, one change at a time.

use crate::snp_vectors::*;
use nsh_cvm::snp::{check, Product, SnpRefusal as R, Tcb};

fn run(report: &[u8], cert: &[u8], f: impl FnOnce(&mut nsh_cvm::snp::SnpPolicy)) -> Option<R> {
    run_on(report, cert, &ALL, f)
}

fn run_on(
    report: &[u8],
    cert: &[u8],
    products: &[(Product, Tcb)],
    f: impl FnOnce(&mut nsh_cvm::snp::SnpPolicy),
) -> Option<R> {
    let m = [measurement(MILAN_A), measurement(MILAN_B)];
    let mut p = policy_for(&m, products);
    f(&mut p);
    let rd = report_data(report.get(..0x4a0).unwrap_or(MILAN_A));
    check(report, cert, &rd, &p).err()
}

fn changed(at: usize, f: impl FnOnce(&mut u8)) -> Vec<u8> {
    let mut r = MILAN_A.to_vec();
    f(&mut r[at]);
    r
}

#[test]
fn format() {
    assert_eq!(run(&MILAN_A[..1183], MILAN_A_VCEK, |_| ()), Some(R::Format));
    assert_eq!(run(&[MILAN_A, &[0]].concat(), MILAN_A_VCEK, |_| ()), Some(R::Format));
    assert_eq!(run(&changed(0, |b| *b = 4), MILAN_A_VCEK, |_| ()), Some(R::Format));
    assert_eq!(run(&changed(0x2a0 + 48, |b| *b = 1), MILAN_A_VCEK, |_| ()), Some(R::Format));
    assert_eq!(run(&changed(0x2e8 + 71, |b| *b = 1), MILAN_A_VCEK, |_| ()), Some(R::Format));
}

#[test]
fn algorithm_cert_and_key_kind() {
    assert_eq!(run(&changed(0x34, |b| *b = 2), MILAN_A_VCEK, |_| ()), Some(R::Algorithm));
    assert_eq!(run(MILAN_A, b"not a certificate", |_| ()), Some(R::Cert));
    assert_eq!(run(MILAN_A, &[MILAN_A_VCEK, &[0]].concat(), |_| ()), Some(R::Cert));
    assert_eq!(run(&changed(0x48, |b| *b |= 1 << 2), MILAN_A_VCEK, |_| ()), Some(R::KeyKind));
    assert_eq!(run(&changed(0x48, |b| *b |= 2 << 2), MILAN_A_VCEK, |_| ()), Some(R::KeyKind));
}

#[test]
fn chain() {
    let genoa = [(Product::Genoa, Tcb::default())];
    assert_eq!(run_on(MILAN_A, MILAN_A_VCEK, &genoa, |_| ()), Some(R::Chain));
    assert_eq!(run_on(MILAN_A, MILAN_A_VCEK, &[], |_| ()), Some(R::Chain));
    assert_eq!(run(MILAN_A, Product::Milan.ask(), |_| ()), Some(R::Chain));
    assert_eq!(run(MILAN_A, Product::Milan.ark(), |_| ()), Some(R::Chain));
    let milan = [(Product::Milan, Tcb::default())];
    assert_eq!(run_on(MILAN_A, TURIN_VCEK, &milan, |_| ()), Some(R::Chain));
}

#[test]
fn signature() {
    assert_eq!(run(MILAN_B, MILAN_A_VCEK, |_| ()), Some(R::Signature));
    assert_eq!(run(MILAN_A, MILAN_B_VCEK, |_| ()), Some(R::Signature));
    assert_eq!(run(MILAN_B, OTHER_CHIP_VCEK, |_| ()), Some(R::Signature));
    assert_eq!(run(MILAN_A, TURIN_VCEK, |_| ()), Some(R::Signature));
    assert_eq!(run(&changed(0x2a0, |b| *b ^= 1), MILAN_A_VCEK, |_| ()), Some(R::Signature));
}

#[test]
fn every_signed_byte_changed_is_refused() {
    for at in 0..0x2a0 {
        let r = changed(at, |b| *b ^= 0x40);
        let m = [measurement(MILAN_A)];
        let got = check(&r, MILAN_A_VCEK, &report_data(MILAN_A), &policy_for(&m, &ALL));
        assert!(got.is_err(), "byte {at:#x} changed and passed");
    }
}

#[test]
fn the_policy_refusals() {
    let r = |f: fn(&mut nsh_cvm::snp::SnpPolicy)| run(MILAN_A, MILAN_A_VCEK, f);
    assert_eq!(r(|p| p.vmpl = 1), Some(R::Vmpl));
    assert_eq!(r(|p| p.measurements = &[]), Some(R::Measurement));
    assert_eq!(run(MILAN_B, MILAN_B_VCEK, |p| p.min_guest_svn = 3), Some(R::GuestSvn));
    let high = [(Product::Milan, Tcb { microcode: 116, ..MILAN_TCB })];
    assert_eq!(r(|_| ()), None);
    assert_eq!(run_on(MILAN_A, MILAN_A_VCEK, &high, |_| ()), Some(R::TcbLow));
    let m = [measurement(MILAN_A)];
    let other = report_data(MILAN_B);
    let got = check(MILAN_A, MILAN_A_VCEK, &other, &policy_for(&m, &ALL));
    assert_eq!(got.err(), Some(R::ReportData));
}
