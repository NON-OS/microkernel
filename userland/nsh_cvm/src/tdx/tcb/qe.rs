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

//! The Intel QE Identity for TDX, `TD_QE` version 2 (Intel PCS API v4,
//! `tdx/certification/v4/qe/identity`), signed like TCB Info, and the grade
//! of one quoting enclave report under it: MRSIGNER, ISVPRODID and the
//! masked MISCSELECT and ATTRIBUTES must match, and the grade is that of
//! the first level whose ISVSVN the enclave meets.

use super::field::{advisories, grade, hex, int, time};
use super::open::{current, signed};
use crate::json::Node;
use crate::tdx::advisory::{Advisories, EMPTY};
use crate::tdx::policy::{TcbGrade, TdxRefusal};
use alloc::vec::Vec;

pub struct QeIdentity {
    pub issued: u64,
    pub next_update: u64,
    pub evaluation: u32,
    pub miscselect: [u8; 4],
    pub misc_mask: [u8; 4],
    pub attributes: [u8; 16],
    pub attr_mask: [u8; 16],
    pub mrsigner: [u8; 32],
    pub prod_id: u16,
    /// (lowest ISVSVN, grade, advisory numbers), in the order Intel lists
    /// them.
    pub levels: Vec<(u16, TcbGrade, Vec<u32>)>,
}

/// The identity in the `enclaveIdentity` body `n`, before any signature
/// check: `open_qe` is the one way to a trusted identity.
pub fn read(n: &Node<'_>) -> Option<QeIdentity> {
    if n.get(b"id")?.str()? != b"TD_QE" || n.get(b"version")?.int()? != 2 {
        return None;
    }
    let level = |l: &Node<'_>| Some((int(l.get(b"tcb")?, b"isvsvn")?, grade(l), advisories(l)?));
    Some(QeIdentity {
        issued: time(n.get(b"issueDate")?)?,
        next_update: time(n.get(b"nextUpdate")?)?,
        evaluation: int(n, b"tcbEvaluationDataNumber")?,
        miscselect: hex(n.get(b"miscselect")?)?,
        misc_mask: hex(n.get(b"miscselectMask")?)?,
        attributes: hex(n.get(b"attributes")?)?,
        attr_mask: hex(n.get(b"attributesMask")?)?,
        mrsigner: hex(n.get(b"mrsigner")?)?,
        prod_id: int(n, b"isvprodid")?,
        levels: n.get(b"tcbLevels")?.items()?.iter().map(level).collect::<Option<_>>()?,
    })
}

/// The QE Identity in `doc`, signed under `chain`, current at `now` and at
/// evaluation `min_evaluation` or later; None otherwise.
pub fn open_qe(
    doc: &[u8],
    chain: &[u8],
    crls: &[&[u8]],
    now: u64,
    min_evaluation: u32,
) -> Option<QeIdentity> {
    let id = signed(doc, chain, crls, now, b"enclaveIdentity", read)?;
    current(id.issued, id.next_update, id.evaluation, now, min_evaluation).then_some(id)
}

fn masked_eq(have: &[u8], mask: &[u8], want: &[u8]) -> bool {
    have.iter().zip(mask).map(|(h, m)| h & m).eq(want.iter().copied())
}

/// The grade of the 384-byte enclave report `qe` under `id`; `Unaccepted`
/// when the enclave is not the one `id` names or meets no level.
pub fn qe_grade(id: &QeIdentity, qe: &[u8; 384]) -> (TcbGrade, Advisories) {
    let prod = u16::from_le_bytes([qe[256], qe[257]]);
    let svn = u16::from_le_bytes([qe[258], qe[259]]);
    let named = qe[128..160] == id.mrsigner
        && prod == id.prod_id
        && masked_eq(&qe[16..20], &id.misc_mask, &id.miscselect)
        && masked_eq(&qe[48..64], &id.attr_mask, &id.attributes);
    let level = id.levels.iter().find(|(min, _, _)| svn >= *min);
    let mut found = Advisories::default();
    match level {
        Some((_, g, ids)) if named && found.extend(ids) => (*g, found),
        _ => (TcbGrade::Unaccepted, EMPTY),
    }
}

/// The grade and advisories of the quoting enclave `qe` under `id`, when its
/// grade is no worse than `worst` and none of its advisories is one of
/// `refused`.
pub fn qe_judge(
    id: &QeIdentity,
    qe: &[u8; 384],
    worst: TcbGrade,
    refused: &[u32],
) -> Result<(TcbGrade, Advisories), TdxRefusal> {
    let (grade, found) = qe_grade(id, qe);
    if grade == TcbGrade::Unaccepted || grade > worst {
        return Err(TdxRefusal::QeIdentity);
    }
    if found.any_of(refused) {
        return Err(TdxRefusal::TcbAdvisory);
    }
    Ok((grade, found))
}
