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

//! Revocation: the AMD revocation lists the client holds, each signed by
//! the pinned ARK of its generation (kdsintf.amd.com,
//! `/vcek/v1/{product}/crl` and `/vlek/v1/{product}/crl`). At least one list
//! of the generation must cover the time of the check, and no list of the
//! generation that covers it may revoke the pinned intermediate or the
//! endorsement key certificate. A list of another issuer, a list whose
//! signature fails and a list out of its time are not read at all.

use super::policy::{KeyKind, SnpPolicy};
use super::product::Product;
use super::refusal::SnpRefusal;
use crate::x509::{parse, parse_crl, Cert};

/// The judgement of `crls` at `now` for a certificate `cert` under the
/// intermediate `pinned` of the root `ark`: refused unless one list `ark`
/// signed covers `now`, and refused if such a list revokes `pinned` or
/// `cert`. Lists of another issuer, with a failing signature or out of
/// their time are not read.
pub fn judge(
    crls: &[&[u8]],
    now: u64,
    ark: &Cert<'_>,
    pinned: &Cert<'_>,
    cert: &Cert<'_>,
) -> Result<(), SnpRefusal> {
    let lists = crls.iter().filter_map(|d| parse_crl(d));
    let mut lists = lists.filter(|c| c.current(now) && c.signed_by(ark)).peekable();
    if lists.peek().is_none() {
        return Err(SnpRefusal::Revocation);
    }
    match lists.any(|l| l.revokes(pinned.serial) || l.revokes(cert.serial)) {
        true => Err(SnpRefusal::Revoked),
        false => Ok(()),
    }
}

/// `judge` with the pinned ARK of `product` and its intermediate for
/// `kind`.
pub fn not_revoked(
    policy: &SnpPolicy<'_>,
    product: Product,
    kind: KeyKind,
    cert: &Cert<'_>,
) -> Result<(), SnpRefusal> {
    let ark = parse(product.ark()).ok_or(SnpRefusal::Revocation)?;
    let pinned = match kind {
        KeyKind::Vcek => product.ask(),
        KeyKind::Vlek => product.asvk(),
    };
    let pinned = parse(pinned).ok_or(SnpRefusal::Revocation)?;
    judge(policy.crls, policy.now, &ark, &pinned, cert)
}
