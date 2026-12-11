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
//! Revocation of a PCK chain: the Intel SGX Root CA list
//! (certificates.trustedservices.intel.com/IntelSGXRootCA.der) must cover
//! the time of the check and not name the PCK Platform or Processor CA, and
//! the list of that CA (api.trustedservices.intel.com, `pckcrl`) must cover
//! it and not name the PCK certificate.

use super::policy::TdxRefusal as R;
use crate::x509::{revoked_under, Cert};

/// Refused unless `root` and `mid` each have a current list in `crls`,
/// and neither revokes the certificate below it.
pub fn judge(
    crls: &[&[u8]],
    now: u64,
    root: &Cert<'_>,
    mid: &Cert<'_>,
    leaf: &Cert<'_>,
) -> Result<(), R> {
    for (issuer, below) in [(root, mid), (mid, leaf)] {
        match revoked_under(crls, now, issuer, &[below.serial]) {
            None => return Err(R::Revocation),
            Some(true) => return Err(R::Revoked),
            Some(false) => {}
        }
    }
    Ok(())
}
