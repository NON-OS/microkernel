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

//! The report fields against the certificate and the policy, in order.
//! `check` calls this only after the report signature has verified under
//! the certificate key; called on its own it judges fields and proves
//! nothing about who wrote them.

use super::policy::{ct_eq, KeyKind, SnpPolicy, SnpVerdict};
use super::product::{Product, Tcb};
use super::refusal::SnpRefusal as R;
use super::report::{self, Report};
use crate::x509::Extensions;

/// Every check after the signature: the chip, the TCB, the guest policy,
/// the VMPL, the report data, the measurement and the guest SVN.
pub fn judge(
    product: Product,
    kind: KeyKind,
    ext: &Extensions<'_>,
    rep: &Report<'_>,
    report_data: &[u8; 64],
    policy: &SnpPolicy<'_>,
) -> Result<SnpVerdict, R> {
    if kind == KeyKind::Vcek && !chip_matches(product, ext, rep.chip_id) {
        return Err(R::ChipId);
    }
    let tcb = tcb_matches(product, ext, rep.reported_tcb).ok_or(R::TcbMismatch)?;
    let min = policy.products.iter().find(|p| p.0 == product).map(|p| p.1).unwrap_or_default();
    if !tcb.at_least(&min) {
        return Err(R::TcbLow);
    }
    if !guest_policy_ok(rep.policy) {
        return Err(R::GuestPolicy);
    }
    if rep.vmpl != policy.vmpl {
        return Err(R::Vmpl);
    }
    if !ct_eq(rep.report_data, report_data) {
        return Err(R::ReportData);
    }
    let release =
        policy.measurements.iter().position(|m| m == rep.measurement).ok_or(R::Measurement)?;
    if rep.guest_svn < policy.min_guest_svn {
        return Err(R::GuestSvn);
    }
    let (chip_id, host_data) = (*rep.chip_id, *rep.host_data);
    Ok(SnpVerdict { product, key: kind, tcb, release, chip_id, host_data })
}

/// No debugging, no migration agent, and the bit every policy sets.
pub fn guest_policy_ok(p: u64) -> bool {
    p & report::POLICY_DEBUG == 0
        && p & report::POLICY_MIGRATE_MA == 0
        && p & report::POLICY_RESERVED_ONE != 0
}

/// The VCEK hwID is the report chip id, on Turin its
/// first 8 bytes, the other 56 zero.
pub fn chip_matches(product: Product, ext: &Extensions<'_>, chip: &[u8; 64]) -> bool {
    let n = product.hwid_len();
    match ext.hwid {
        Some(h) => h.len() == n && h == &chip[..n] && chip[n..].iter().all(|&b| b == 0),
        None => false,
    }
}

/// The report TCB, when the certificate names exactly it and the report
/// sets no reserved byte. A Turin certificate names the FMC; the others
/// must not.
pub fn tcb_matches(product: Product, ext: &Extensions<'_>, reported: u64) -> Option<Tcb> {
    if reported & product.tcb_reserved() != 0 {
        return None;
    }
    let t = product.tcb(reported);
    let s = ext.spl;
    let fmc_ok = match product {
        Product::Turin => s.fmc == Some(t.fmc),
        _ => s.fmc.is_none(),
    };
    let same = s.boot_loader == Some(t.boot_loader)
        && s.tee == Some(t.tee)
        && s.snp == Some(t.snp)
        && s.microcode == Some(t.microcode);
    (fmc_ok && same).then_some(t)
}
