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

//! The advisories of a QE Identity level: read from its `advisoryIDs`,
//! carried by the grade of the quoting enclave, and judged against the
//! advisories a policy refuses, then joined with the verdict of the
//! platform and module.

use super::tdx_qe_identity::{identity, report};
use crate::tdx_vectors::*;
use nsh_cvm::json::parse;
use nsh_cvm::tdx::advisory::{join_qe, Advisories};
use nsh_cvm::tdx::tcb::{qe_grade, qe_judge, read_qe_identity, QeIdentity};
use nsh_cvm::tdx::{TcbGrade, TdxRefusal as R, TdxVerdict};

/// The recorded identity with its one level carrying `ids`.
fn with_advisories(ids: &[u32]) -> QeIdentity {
    let mut id = identity();
    id.levels = vec![(4, TcbGrade::UpToDate, ids.to_vec())];
    id
}

#[test]
fn the_advisories_of_the_enclave_level_are_read_and_judged() {
    let r = report(V4);
    let id = with_advisories(&[1313, 837]);
    let (grade, found) = qe_grade(&id, &r);
    assert_eq!((grade, found.ids()), (TcbGrade::UpToDate, &[837, 1313][..]));
    let judged = |refused: &[u32]| qe_judge(&id, &r, TcbGrade::UpToDate, refused).err();
    assert_eq!(judged(&[1313]), Some(R::TcbAdvisory));
    assert_eq!(judged(&[1312]), None);
    let mut unnamed = r;
    unnamed[128] ^= 1;
    assert_eq!(qe_grade(&id, &unnamed).1.ids(), &[] as &[u32]);
    let full: Vec<u32> = (0..65).collect();
    assert_eq!(qe_grade(&with_advisories(&full), &r).0, TcbGrade::Unaccepted);
}

#[test]
fn the_advisory_ids_of_a_level_are_read() {
    let text = core::str::from_utf8(QE_IDENTITY).unwrap();
    let marked =
        text.replacen("\"tcbStatus\"", "\"advisoryIDs\":[\"INTEL-SA-00837\"],\"tcbStatus\"", 1);
    assert_ne!(marked, text);
    let top = parse(marked.as_bytes()).unwrap();
    let id = read_qe_identity(top.get(b"enclaveIdentity").unwrap()).unwrap();
    assert_eq!(id.levels[0].2, vec![837]);
    let bad = text.replacen("\"tcbStatus\"", "\"advisoryIDs\":[\"INTEL-SA-12a\"],\"tcbStatus\"", 1);
    let top = parse(bad.as_bytes()).unwrap();
    assert!(read_qe_identity(top.get(b"enclaveIdentity").unwrap()).is_none());
}

fn set(ids: impl IntoIterator<Item = u32>) -> Advisories {
    let mut a = Advisories::default();
    assert!(ids.into_iter().all(|id| a.insert(id)));
    a
}

#[test]
fn the_enclave_joins_its_grade_and_advisories_to_the_verdict() {
    let v = TdxVerdict {
        version: 4,
        tee_tcb_svn: [0; 16],
        fmspc: [0; 6],
        tcb: TcbGrade::UpToDate,
        advisories: set([837, 1313]),
        release: 0,
        rtmr3: [0; 48],
    };
    let joined = join_qe(v, TcbGrade::OutOfDate, &set([615, 837])).unwrap();
    assert_eq!((joined.tcb, joined.advisories.ids()), (TcbGrade::OutOfDate, &[615, 837, 1313][..]));
    let kept = join_qe(TdxVerdict { tcb: TcbGrade::OutOfDate, ..v }, TcbGrade::UpToDate, &set([]));
    assert_eq!(kept.unwrap().tcb, TcbGrade::OutOfDate);
    let full = TdxVerdict { advisories: set(0..64), ..v };
    assert_eq!(join_qe(full, TcbGrade::UpToDate, &set([64])).err(), Some(R::QeIdentity));
    assert_eq!(join_qe(full, TcbGrade::UpToDate, &set([63])).unwrap().advisories, set(0..64));
}
