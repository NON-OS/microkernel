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

//! The TD report against the PCK, the Intel TCB Info and the policy, in
//! order. `check` calls
//! this only after the quote signature has verified; called on its own it
//! judges fields and proves nothing about who wrote them.

use super::pck::{Pck, SgxTcb};
use super::policy::{TcbGrade, TdxPolicy, TdxRefusal as R, TdxRelease, TdxVerdict};
use super::tcb;
use crate::snp::ct_eq;

/// The DEBUG bit of TD_ATTRIBUTES (TUD bit 0).
pub const TD_DEBUG: u64 = 1;

fn field<const N: usize>(body: &[u8], at: usize) -> [u8; N] {
    let mut out = [0u8; N];
    if let Some(src) = body.get(at..at + N) {
        out.copy_from_slice(src);
    }
    out
}

/// Whether every byte of `have` is at least the byte of `min` beside it.
pub fn at_least(have: &[u8], min: &[u8]) -> bool {
    have.len() == min.len() && have.iter().zip(min).all(|(h, m)| h >= m)
}

/// Whether the PCK platform TCB is at least `min`.
pub fn sgx_at_least(have: &SgxTcb, min: &SgxTcb) -> bool {
    at_least(&have.components, &min.components) && have.pce_svn >= min.pce_svn
}

/// Every check after the signature: the TCB, the TDX module, the debug
/// bit, the report data, the measurement and the launch configuration.
pub fn judge(
    version: u16,
    body: &[u8],
    pck: &Pck,
    report_data: &[u8; 64],
    policy: &TdxPolicy<'_>,
) -> Result<TdxVerdict, R> {
    let tee_tcb_svn: [u8; 16] = field(body, 0);
    if !at_least(&tee_tcb_svn, &policy.min_tee_tcb_svn)
        || !sgx_at_least(&pck.tcb, &policy.min_sgx_tcb)
    {
        return Err(R::TcbLow);
    }
    // An Intel-signed TDX module has a zero MRSIGNERSEAM and no SEAM
    // attributes.
    if field::<48>(body, 64) != [0; 48] || field::<8>(body, 112) != [0; 8] {
        return Err(R::Seam);
    }
    let info = tcb::open(
        policy.tcb_info,
        policy.tcb_chain,
        policy.crls,
        policy.now,
        policy.min_tcb_evaluation,
    )
    .filter(|i| i.fmspc == pck.fmspc)
    .ok_or(R::TcbInfo)?;
    let seam = (field(body, 64), field(body, 112));
    let (grade, advisories) = tcb::grade(&info, &pck.tcb, &tee_tcb_svn, &seam);
    if grade > policy.worst_tcb || grade == TcbGrade::Unaccepted {
        return Err(R::TcbStatus);
    }
    if advisories.any_of(policy.refused_advisories) {
        return Err(R::TcbAdvisory);
    }
    if u64::from_le_bytes(field(body, 120)) & TD_DEBUG != 0 {
        return Err(R::Debug);
    }
    if !ct_eq(&body[520..584], report_data) {
        return Err(R::ReportData);
    }
    let here = TdxRelease {
        mrtd: field(body, 136),
        rtmr: [field(body, 328), field(body, 376), field(body, 424)],
    };
    let release = policy.releases.iter().position(|r| *r == here).ok_or(R::Measurement)?;
    let config: [[u8; 48]; 3] = [field(body, 184), field(body, 232), field(body, 280)];
    if config != policy.config {
        return Err(R::Config);
    }
    let rtmr3 = field(body, 472);
    Ok(TdxVerdict {
        version,
        tee_tcb_svn,
        fmspc: pck.fmspc,
        tcb: grade,
        advisories,
        release,
        rtmr3,
    })
}
