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

//! ServerKeyExchange for ECDHE: a named P-256 point and its signature under
//! a scheme the hello listed.

extern crate alloc;

use alloc::vec::Vec;

use super::super::constants::*;
use super::super::error::Tls12Error;
use super::cursor::Cursor;

pub struct KeyExchange {
    /// The P-256 point of the server, uncompressed.
    pub point: [u8; 65],
    /// curve_type through the point: what the signature covers after the
    /// two randoms.
    pub params: Vec<u8>,
    pub scheme: u16,
    pub signature: Vec<u8>,
}

/// ServerKeyExchange for ECDHE (RFC 8422 5.4, RFC 5246 7.4.3): a named
/// P-256 point and a signature under one of the schemes the client listed.
pub fn key_exchange(body: &[u8]) -> Result<KeyExchange, Tls12Error> {
    let mut c = Cursor::new(body);
    if c.u8()? != CURVE_TYPE_NAMED || c.u16()? != GROUP_P256 {
        return Err(Tls12Error::Unoffered);
    }
    if c.u8()? != 65 {
        return Err(Tls12Error::Malformed);
    }
    let raw = c.take(65)?;
    if raw[0] != 0x04 {
        return Err(Tls12Error::Malformed);
    }
    let mut point = [0u8; 65];
    point.copy_from_slice(raw);
    let params = body[..c.at].to_vec();
    let scheme = c.u16()?;
    if !SIGNATURES.contains(&scheme) {
        return Err(Tls12Error::Unoffered);
    }
    let len = usize::from(c.u16()?);
    let signature = c.take(len)?.to_vec();
    if !c.done() || signature.is_empty() {
        return Err(Tls12Error::Malformed);
    }
    Ok(KeyExchange { point, params, scheme, signature })
}
