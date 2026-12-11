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

//! ServerHello, held to TLS 1.2, a suite offered, no compression and only
//! the extensions the hello sent.

extern crate alloc;

use alloc::vec::Vec;

use super::super::constants::*;
use super::super::error::Tls12Error;
use super::cursor::Cursor;

pub struct ServerHello {
    pub random: [u8; 32],
    pub suite: u16,
    /// The server agreed to the extended master secret.
    pub ems: bool,
}

/// ServerHello (RFC 5246 7.4.1.3). The server must pick TLS 1.2, one of the
/// client suites and no compression, and may only answer extensions the
/// client sent.
pub fn server_hello(body: &[u8]) -> Result<ServerHello, Tls12Error> {
    let mut c = Cursor::new(body);
    if c.u16()? != VERSION {
        return Err(Tls12Error::Unoffered);
    }
    let mut random = [0u8; 32];
    random.copy_from_slice(c.take(32)?);
    if &random[24..] == DOWNGRADE_TLS12 {
        return Err(Tls12Error::Downgrade);
    }
    let session = usize::from(c.u8()?);
    if session > 32 {
        return Err(Tls12Error::Malformed);
    }
    c.take(session)?;
    let suite = c.u16()?;
    if !SUITES.contains(&suite) {
        return Err(Tls12Error::Unoffered);
    }
    if c.u8()? != 0 {
        return Err(Tls12Error::Unoffered);
    }
    let mut ems = false;
    if !c.done() {
        let len = usize::from(c.u16()?);
        let mut e = Cursor::new(c.take(len)?);
        let mut seen: Vec<u16> = Vec::new();
        while !e.done() {
            let kind = e.u16()?;
            let len = usize::from(e.u16()?);
            let data = e.take(len)?;
            if seen.contains(&kind) {
                return Err(Tls12Error::Malformed);
            }
            seen.push(kind);
            match kind {
                EXT_EXTENDED_MASTER_SECRET if data.is_empty() => ems = true,
                // RFC 5746 3.4: on an initial handshake the server
                // renegotiated_connection is empty.
                EXT_RENEGOTIATION_INFO if data == [0] => {}
                EXT_EC_POINT_FORMATS if point_formats_ok(data) => {}
                EXT_SERVER_NAME if data.is_empty() => {}
                EXT_EXTENDED_MASTER_SECRET
                | EXT_RENEGOTIATION_INFO
                | EXT_EC_POINT_FORMATS
                | EXT_SERVER_NAME => return Err(Tls12Error::Malformed),
                _ => return Err(Tls12Error::Unoffered),
            }
        }
    }
    if !c.done() {
        return Err(Tls12Error::Malformed);
    }
    Ok(ServerHello { random, suite, ems })
}

/// The point formats of the server must include the uncompressed one the client sends.
fn point_formats_ok(data: &[u8]) -> bool {
    match data.split_first() {
        Some((&n, list)) => usize::from(n) == list.len() && list.contains(&POINT_UNCOMPRESSED),
        None => false,
    }
}
