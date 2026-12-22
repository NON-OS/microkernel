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

//! The Intel QE Identity for TDX: the recorded file under the recorded
//! chain, every change that must refuse it, and the grade of the recorded
//! quoting enclave one field at a time.

use crate::tdx_vectors::*;
use nsh_cvm::tdx::tcb::{open_qe, qe_grade, QeIdentity};
use nsh_cvm::tdx::{check, quote, sigdata, TcbGrade, TdxPolicy, TdxRefusal as R};

/// The issueDate and nextUpdate: 2026-12-10 09:31:12 UTC and 30 days on.
const ISSUED: u64 = 1_796_895_072;
const NEXT: u64 = 1_799_487_072;

fn opens(doc: &[u8], now: u64, min: u32) -> bool {
    open_qe(doc, TCB_CHAIN, &INTEL_CRLS, now, min).is_some()
}

pub(super) fn identity() -> QeIdentity {
    open_qe(QE_IDENTITY, TCB_CHAIN, &INTEL_CRLS, TDX_NOW, 20).unwrap()
}

pub(super) fn report(q: &[u8]) -> [u8; 384] {
    *sigdata::parse(quote::parse(q).unwrap().sig_data).unwrap().qe_report
}

#[test]
fn the_recorded_file_opens_inside_its_window() {
    let id = identity();
    assert_eq!((id.issued, id.next_update, id.evaluation, id.prod_id), (ISSUED, NEXT, 20, 2));
    assert_eq!(id.levels, vec![(4, TcbGrade::UpToDate, vec![])]);
    assert!(opens(QE_IDENTITY, ISSUED, 0) && opens(QE_IDENTITY, NEXT - 1, 0));
    assert!(!opens(QE_IDENTITY, ISSUED - 1, 0));
    assert!(!opens(QE_IDENTITY, NEXT, 0));
    assert!(!opens(QE_IDENTITY, TDX_NOW, 21));
    assert!(!opens(TCB_V4, TDX_NOW, 0), "TCB Info is not a QE Identity");
}

#[test]
fn every_byte_of_the_signed_body_and_the_signature_counts() {
    let body = QE_IDENTITY.windows(11).position(|w| w == b"{\"id\":\"TD_Q").unwrap();
    for at in body..QE_IDENTITY.len() - 1 {
        let mut d = QE_IDENTITY.to_vec();
        d[at] ^= 0x01;
        assert!(!opens(&d, TDX_NOW, 0), "byte {at} changed and opened");
    }
}

#[test]
fn the_recorded_enclaves_are_up_to_date_and_each_field_counts() {
    let id = identity();
    for q in [V4, V5] {
        assert_eq!(qe_grade(&id, &report(q)).0, TcbGrade::UpToDate);
    }
    let graded = |f: &dyn Fn(&mut [u8; 384])| {
        let mut r = report(V4);
        f(&mut r);
        qe_grade(&id, &r).0
    };
    // ISVSVN below the only level, 4.
    assert_eq!(graded(&|r| r[258..260].copy_from_slice(&3u16.to_le_bytes())), TcbGrade::Unaccepted);
    assert_eq!(graded(&|r| r[258..260].copy_from_slice(&4u16.to_le_bytes())), TcbGrade::UpToDate);
    assert_eq!(graded(&|r| r[128] ^= 1), TcbGrade::Unaccepted, "MRSIGNER");
    assert_eq!(graded(&|r| r[256] = 1), TcbGrade::Unaccepted, "ISVPRODID");
    assert_eq!(graded(&|r| r[16] |= 1), TcbGrade::Unaccepted, "MISCSELECT");
    assert_eq!(graded(&|r| r[48] |= 2), TcbGrade::Unaccepted, "DEBUG");
    // ATTRIBUTES bit 2 and the upper eight bytes are outside the mask.
    assert_eq!(graded(&|r| r[48] ^= 4), TcbGrade::UpToDate);
    assert_eq!(graded(&|r| r[63] ^= 0xff), TcbGrade::UpToDate);
}

#[test]
fn the_check_refuses_a_qe_identity_that_does_not_fit() {
    let r = [release(V4)];
    let run = |f: &dyn Fn(&mut TdxPolicy)| {
        let mut p = policy(&r, V4);
        f(&mut p);
        check(V4, &report_data(V4), &p)
    };
    assert!(run(&|_| ()).is_ok());
    assert_eq!(run(&|p| p.qe_identity = TCB_V4).err(), Some(R::QeCollateral));
    assert_eq!(run(&|p| p.qe_identity = b"").err(), Some(R::QeCollateral));
    assert_eq!(run(&|p| p.now = ISSUED - 1).err(), Some(R::QeCollateral));
    assert_eq!(run(&|p| p.min_tcb_evaluation = 21).err(), Some(R::QeCollateral));
    assert_eq!(run(&|p| p.tcb_chain = b"").err(), Some(R::QeCollateral));
}
