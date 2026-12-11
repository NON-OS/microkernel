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
//! One issuer and its revocation lists: the lists it signed that cover a
//! time, and whether any of them names a serial. A list of another issuer,
//! with a failing signature or out of its time is not read.

use super::{parse_crl, Cert};

/// Whether the current lists `issuer` signed in `crls` revoke any of
/// `serials` at `now`: None when no such list exists.
pub fn revoked_under(
    crls: &[&[u8]],
    now: u64,
    issuer: &Cert<'_>,
    serials: &[&[u8]],
) -> Option<bool> {
    let lists = crls.iter().filter_map(|d| parse_crl(d));
    let mut lists = lists.filter(|c| c.current(now) && c.signed_by(issuer)).peekable();
    lists.peek()?;
    Some(lists.any(|l| serials.iter().any(|s| l.revokes(s))))
}
