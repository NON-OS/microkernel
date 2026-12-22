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

//! Reading a certificate (RFC 5280, 4.1): version 3, the signature
//! algorithm the same inside and outside the TBS, and nothing trailing at
//! any level.

use super::{ext, key, time, Cert};
use crate::der::{Der, INTEGER, SEQUENCE};

/// The largest certificate read: a vendor certificate is under 2 KiB.
pub const MAX_CERT: usize = 8192;

/// The certificate in `der`, which must be the whole of it.
pub fn parse(der: &[u8]) -> Option<Cert<'_>> {
    if der.len() > MAX_CERT {
        return None;
    }
    let mut top = Der::new(der);
    let mut cert = top.inner(SEQUENCE)?;
    if !top.is_empty() {
        return None;
    }
    let tbs = cert.take(SEQUENCE)?;
    let alg = cert.take(SEQUENCE)?.whole;
    let sig = cert.bits()?;
    if !cert.is_empty() {
        return None;
    }
    let mut t = Der::new(tbs.body);
    let version = t.inner(0xa0)?.body(INTEGER)?;
    if version != [2] {
        return None;
    }
    let serial = t.body(INTEGER)?;
    if t.take(SEQUENCE)?.whole != alg {
        return None;
    }
    let issuer = t.take(SEQUENCE)?.whole;
    let mut validity = t.inner(SEQUENCE)?;
    let (not_before, not_after) = (time::read(&mut validity)?, time::read(&mut validity)?);
    if !validity.is_empty() || not_after < not_before {
        return None;
    }
    let subject = t.take(SEQUENCE)?.whole;
    let key = key::read(t.take(SEQUENCE)?.body)?;
    // Issuer and subject unique ids (tags 0x81, 0x82) are not used by the
    // vendors; a certificate with either is refused.
    let ext = match t.optional(0xa3) {
        Some(e) => ext::read(Der::new(e.body).body(SEQUENCE)?)?,
        None => ext::Extensions::default(),
    };
    if !t.is_empty() {
        return None;
    }
    Some(Cert {
        tbs: tbs.whole,
        serial,
        alg,
        sig,
        issuer,
        subject,
        not_before,
        not_after,
        key,
        ext,
    })
}
