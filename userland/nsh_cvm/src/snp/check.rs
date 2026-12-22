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

//! The check of one SEV-SNP report, in order. The report fields are
//! judged only once its signature has verified under a key the pinned
//! chain endorses, so nothing the host chose is read before that.

use super::chain::endorse;
use super::fields::judge;
use super::policy::{KeyKind, SnpPolicy, SnpVerdict};
use super::refusal::SnpRefusal as R;
use super::report::{self, SIGNED_LEN};
use crate::x509::{parse, verify_p384, Key};
use sha2::{Digest, Sha384};

/// Checks `report` and the endorsement key certificate `cert` the host
/// sent, for the `report_data` of this handshake, against `policy`.
pub fn check(
    report: &[u8],
    cert: &[u8],
    report_data: &[u8; 64],
    policy: &SnpPolicy<'_>,
) -> Result<SnpVerdict, R> {
    let rep = report::parse(report).ok_or(R::Format)?;
    if rep.signature_algo != report::ECDSA_P384_SHA384 {
        return Err(R::Algorithm);
    }
    let cert = parse(cert).filter(|c| c.valid_at(policy.now)).ok_or(R::Cert)?;
    let kind = match rep.signing_key {
        0 => KeyKind::Vcek,
        1 => KeyKind::Vlek,
        _ => return Err(R::KeyKind),
    };
    let product = endorse(&cert, kind, policy.products)?;
    super::revoke::not_revoked(policy, product, kind, &cert)?;
    let Key::P384(q) = cert.key else { return Err(R::KeyType) };
    let digest: [u8; 48] = Sha384::digest(&rep.bytes[..SIGNED_LEN]).into();
    if !verify_p384(q, &digest, &rep.r, &rep.s) {
        return Err(R::Signature);
    }
    judge(product, kind, &cert.ext, &rep, report_data, policy)
}
