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

//! The check of one TDX quote, in order. The TD report is judged only once
//! the quote signature has verified under an attestation key that a
//! genuine Intel quoting enclave, on a platform whose PCK chains to the
//! pinned root, vouched for.

use super::fields::judge;
use super::pck;
use super::policy::{TcbGrade, TdxPolicy, TdxRefusal as R, TdxVerdict};
use super::quote::{self, QuoteFault};
use super::sigdata;
use super::tcb;
use crate::snp::ct_eq;
use crate::x509::verify_p256;
use sha2::{Digest, Sha256};

/// MRSIGNER of the Intel TDX quoting enclave, and its ISVPRODID.
pub const INTEL_QE_MRSIGNER: [u8; 32] = [
    0xdc, 0x9e, 0x2a, 0x7c, 0x6f, 0x94, 0x8f, 0x17, 0x47, 0x4e, 0x34, 0xa7, 0xfc, 0x43, 0xed, 0x03,
    0x0f, 0x7c, 0x15, 0x63, 0xf1, 0xba, 0xbd, 0xdf, 0x63, 0x40, 0xc8, 0x2e, 0x0e, 0x54, 0xa8, 0xc5,
];
pub const TDX_QE_PROD_ID: u16 = 2;
/// The DEBUG bit of an enclave ATTRIBUTES.
const QE_DEBUG: u8 = 1 << 1;

fn point(xy: &[u8; 64]) -> [u8; 65] {
    let mut p = [0x04; 65];
    p[1..].copy_from_slice(xy);
    p
}

fn halves(rs: &[u8; 64]) -> ([u8; 32], [u8; 32]) {
    let (r, s) = rs.split_at(32);
    (r.try_into().unwrap_or([0; 32]), s.try_into().unwrap_or([0; 32]))
}

/// Checks `quote` for this handshake `report_data` against `policy`.
pub fn check(
    quote: &[u8],
    report_data: &[u8; 64],
    policy: &TdxPolicy<'_>,
) -> Result<TdxVerdict, R> {
    let q = quote::parse(quote).map_err(|f| match f {
        QuoteFault::Format => R::Format,
        QuoteFault::Version => R::Version,
        QuoteFault::KeyType => R::KeyType,
        QuoteFault::Tee => R::Tee,
        QuoteFault::QeVendor => R::QeVendor,
        QuoteFault::Body => R::Body,
    })?;
    let sd = sigdata::parse(q.sig_data).ok_or(R::CertData)?;
    let pck = pck::check(sd.pem, policy.crls, policy.now)?;
    let (r, s) = halves(sd.qe_sig);
    if !verify_p256(&pck.key, &Sha256::digest(sd.qe_report), &r, &s) {
        return Err(R::QeSignature);
    }
    let qe = sd.qe_report;
    let mut bound = [0u8; 64];
    bound[..32].copy_from_slice(
        &Sha256::new().chain_update(sd.attest_key).chain_update(sd.qe_auth).finalize(),
    );
    if !ct_eq(&qe[320..384], &bound) {
        return Err(R::QeBinding);
    }
    let prod = u16::from_le_bytes([qe[256], qe[257]]);
    let svn = u16::from_le_bytes([qe[258], qe[259]]);
    if qe[128..160] != INTEL_QE_MRSIGNER
        || prod != TDX_QE_PROD_ID
        || qe[48] & QE_DEBUG != 0
        || svn < policy.min_qe_svn
    {
        return Err(R::QeIdentity);
    }
    let p = policy;
    let id = tcb::open_qe(p.qe_identity, p.tcb_chain, p.crls, p.now, p.min_tcb_evaluation)
        .ok_or(R::QeCollateral)?;
    let qe_grade = tcb::qe_grade(&id, qe);
    if qe_grade == TcbGrade::Unaccepted || qe_grade > p.worst_tcb {
        return Err(R::QeIdentity);
    }
    let (r, s) = halves(sd.quote_sig);
    if !verify_p256(&point(sd.attest_key), &Sha256::digest(q.signed), &r, &s) {
        return Err(R::Signature);
    }
    let v = judge(q.version, q.body, &pck, report_data, policy)?;
    Ok(TdxVerdict { tcb: v.tcb.max(qe_grade), ..v })
}
