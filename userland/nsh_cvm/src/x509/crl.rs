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

//! Reading a certificate revocation list (RFC 5280, 5.1): version 2, the
//! signature algorithm the same inside and outside the TBS, a next update
//! always present, and nothing trailing at any level. Entry and list
//! extensions are kept unread: what the check needs of a list is who
//! signed it, the time it covers and the serials it revokes.

use super::{time, Cert};
use crate::der::{Der, INTEGER, SEQUENCE};

/// The largest list read: every AMD list is under 1 KiB.
pub const MAX_CRL: usize = 65_536;

/// One list, every field a slice of the bytes it was read from.
pub struct Crl<'a> {
    /// The TBSCertList whole: what the issuer signed.
    pub tbs: &'a [u8],
    pub alg: &'a [u8],
    pub sig: &'a [u8],
    /// The issuer Name whole, compared byte for byte.
    pub issuer: &'a [u8],
    /// thisUpdate and nextUpdate, in seconds since 1970.
    pub this_update: u64,
    pub next_update: u64,
    /// The content of revokedCertificates, read entry by entry.
    revoked: &'a [u8],
}

/// The list in `der`, which must be the whole of it.
pub fn parse_crl(der: &[u8]) -> Option<Crl<'_>> {
    if der.len() > MAX_CRL {
        return None;
    }
    let mut top = Der::new(der);
    let mut list = top.inner(SEQUENCE)?;
    let tbs = list.take(SEQUENCE)?;
    let alg = list.take(SEQUENCE)?.whole;
    let sig = list.bits()?;
    if !top.is_empty() || !list.is_empty() {
        return None;
    }
    let mut t = Der::new(tbs.body);
    if t.body(INTEGER)? != [1] || t.take(SEQUENCE)?.whole != alg {
        return None;
    }
    let issuer = t.take(SEQUENCE)?.whole;
    let (this_update, next_update) = (time::read(&mut t)?, time::read(&mut t)?);
    let revoked = t.optional(SEQUENCE).map_or(&[][..], |r| r.body);
    t.optional(0xa0);
    if !t.is_empty() || next_update <= this_update {
        return None;
    }
    let crl = Crl { tbs: tbs.whole, alg, sig, issuer, this_update, next_update, revoked };
    crl.serials().all(|s| s.is_some()).then_some(crl)
}

/// One revokedCertificates entry: its serial, its date, and its
/// extensions if any.
fn entry<'a>(d: &mut Der<'a>) -> Option<&'a [u8]> {
    let mut e = d.inner(SEQUENCE)?;
    let serial = e.body(INTEGER)?;
    time::read(&mut e)?;
    e.optional(SEQUENCE);
    e.is_empty().then_some(serial)
}

impl<'a> Crl<'a> {
    /// The serial of each entry, or None for an entry not in the shape
    /// of RFC 5280, 5.1.2.6.
    fn serials(&self) -> impl Iterator<Item = Option<&'a [u8]>> {
        let mut d = Der::new(self.revoked);
        core::iter::from_fn(move || {
            if d.is_empty() {
                return None;
            }
            let s = entry(&mut d);
            if s.is_none() {
                d = Der::new(&[]);
            }
            Some(s)
        })
    }

    /// Whether `issuer` signed this list: its subject is the issuer of the
    /// list and its key verifies the signature.
    pub fn signed_by(&self, issuer: &Cert<'_>) -> bool {
        self.issuer == issuer.subject && issuer.key.verifies(self.alg, self.tbs, self.sig)
    }

    /// Whether the list covers `now`: from thisUpdate, before nextUpdate.
    pub fn current(&self, now: u64) -> bool {
        self.this_update <= now && now < self.next_update
    }

    /// Whether the list revokes the certificate with this serial, the
    /// INTEGER content as the certificate carries it.
    pub fn revokes(&self, serial: &[u8]) -> bool {
        self.serials().any(|s| s == Some(serial))
    }
}
