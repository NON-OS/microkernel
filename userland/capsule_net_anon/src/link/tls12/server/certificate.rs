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

//! Certificate and CertificateRequest, each read within its stated
//! bounds.

extern crate alloc;

use alloc::vec::Vec;

use super::super::error::Tls12Error;
use super::cursor::Cursor;

/// Certificate (RFC 5246 7.4.2): the leaf, DER. Further certificates are
/// read for their bounds and not used; the CERTS cell is what vouches for
/// the leaf.
pub fn certificate(body: &[u8]) -> Result<Vec<u8>, Tls12Error> {
    let mut c = Cursor::new(body);
    let total = c.u24()?;
    let mut list = Cursor::new(c.take(total)?);
    if !c.done() {
        return Err(Tls12Error::Malformed);
    }
    let mut leaf = None;
    while !list.done() {
        let len = list.u24()?;
        let cert = list.take(len)?;
        if cert.is_empty() {
            return Err(Tls12Error::Malformed);
        }
        if leaf.is_none() {
            leaf = Some(cert.to_vec());
        }
    }
    leaf.ok_or(Tls12Error::Malformed)
}

/// CertificateRequest (RFC 5246 7.4.4). Every Tor-lineage relay sends one;
/// this client answers it with an empty Certificate, which the relay
/// accepts, since a client proves nothing at this layer. It is read only
/// for its bounds.
pub fn certificate_request(body: &[u8]) -> Result<(), Tls12Error> {
    let mut c = Cursor::new(body);
    let types = usize::from(c.u8()?);
    c.take(types)?;
    let sigs = usize::from(c.u16()?);
    if sigs % 2 != 0 {
        return Err(Tls12Error::Malformed);
    }
    c.take(sigs)?;
    let names = usize::from(c.u16()?);
    c.take(names)?;
    if c.done() {
        Ok(())
    } else {
        Err(Tls12Error::Malformed)
    }
}
