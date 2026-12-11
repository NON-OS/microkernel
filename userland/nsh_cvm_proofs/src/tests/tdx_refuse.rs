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

//! Each refusal `check` reaches on a recorded quote, one change at a time.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::{check, TdxPolicy, TdxRefusal as R};

fn run(q: &[u8], f: impl FnOnce(&mut TdxPolicy)) -> Option<R> {
    let r = [release(V4)];
    let mut p = policy(&r, V4);
    f(&mut p);
    check(q, &report_data(V4), &p).err()
}

fn changed(at: usize, f: impl FnOnce(&mut u8)) -> Vec<u8> {
    let mut q = V4.to_vec();
    f(&mut q[at]);
    q
}

/// Where the parts of the version 4 quote sit.
const SIG_DATA: usize = 48 + 584 + 4;
const QE_REPORT: usize = SIG_DATA + 134;
const QE_AUTH: usize = QE_REPORT + 384 + 64 + 2;

#[test]
fn the_header() {
    assert_eq!(run(&V4[..47], |_| ()), Some(R::Format));
    assert_eq!(run(&[V4, &[0]].concat(), |_| ()), Some(R::Format));
    assert_eq!(run(&changed(0, |b| *b = 3), |_| ()), Some(R::Version));
    assert_eq!(run(&changed(2, |b| *b = 3), |_| ()), Some(R::KeyType));
    assert_eq!(run(&changed(4, |b| *b = 0x80), |_| ()), Some(R::Tee));
    assert_eq!(run(&changed(12, |b| *b ^= 1), |_| ()), Some(R::QeVendor));
    assert_eq!(run(V5_BODY4, |_| ()), Some(R::Body));
}

#[test]
fn the_certification_data_and_the_pck_chain() {
    assert_eq!(run(&changed(SIG_DATA + 128, |b| *b = 7), |_| ()), Some(R::CertData));
    assert_eq!(run(&changed(SIG_DATA + 130, |b| *b ^= 1), |_| ()), Some(R::CertData));
    // A byte inside the base64 of the PCK certificate.
    assert_eq!(run(&changed(QE_AUTH + 32 + 6 + 200, |b| *b ^= 0x01), |_| ()), Some(R::PckChain));
    let pem_at = QE_AUTH + 32 + 6;
    assert_eq!(run(&changed(pem_at, |b| *b = b'X'), |_| ()), Some(R::PckChain));
}

#[test]
fn the_quoting_enclave() {
    assert_eq!(run(&changed(QE_REPORT + 1, |b| *b ^= 1), |_| ()), Some(R::QeSignature));
    assert_eq!(run(&changed(QE_REPORT + 384, |b| *b ^= 1), |_| ()), Some(R::QeSignature));
    assert_eq!(run(&changed(QE_AUTH, |b| *b ^= 1), |_| ()), Some(R::QeBinding));
    assert_eq!(run(&changed(SIG_DATA + 64, |b| *b ^= 1), |_| ()), Some(R::QeBinding));
    assert_eq!(run(V4, |p| p.min_qe_svn = 7), Some(R::QeIdentity));
}

#[test]
fn the_quote_signature() {
    assert_eq!(run(&changed(48 + 600, |b| *b ^= 1), |_| ()), Some(R::Signature));
    assert_eq!(run(&changed(SIG_DATA, |b| *b ^= 1), |_| ()), Some(R::Signature));
    for at in 0..48 + 584 {
        let q = changed(at, |b| *b ^= 0x20);
        assert!(run(&q, |_| ()).is_some(), "byte {at} changed and passed");
    }
}

#[test]
fn the_policy_refusals() {
    assert_eq!(run(V4, |_| ()), None);
    assert_eq!(run(V4, |p| p.min_tee_tcb_svn[0] = 7), Some(R::TcbLow));
    assert_eq!(run(V4, |p| p.min_sgx_tcb.pce_svn = u16::MAX), Some(R::TcbLow));
    assert_eq!(run(V4, |p| p.releases = &[]), Some(R::Measurement));
    assert_eq!(run(V4, |p| p.config[1][0] = 1), Some(R::Config));
    let r = [release(V4)];
    let got = check(V4, &report_data(V5), &policy(&r, V4));
    assert_eq!(got.err(), Some(R::ReportData));
}
