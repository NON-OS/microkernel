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

//! The handshake itself: a request and a 64 KiB answer whose every byte is
//! checked, then the same root asked to accept the leaf for a name it does
//! not carry.

use std::io::{Read, Write};
use std::net::SocketAddr;

use rustls::pki_types::ServerName;
use rustls::{ClientConnection, StreamOwned};

use super::setup::{config, dial, is_name_refusal};

/// The one name the leaf of the root is for.
const HOST: &str = "tls-proof.std.nonos.test";
/// A name the leaf does not carry: the handshake must refuse it.
const OTHER: &str = "other.std.nonos.test";
const PEER: &str = "10.0.2.2:4593";
/// What the client sends, and how much the server answers with.
const HELLO: &[u8] = b"NONOS std tls proof\n";
const TOTAL: usize = 64 * 1024;

/// Ok(None) is a skip: nothing listens at the peer.
pub(super) fn run() -> Result<Option<String>, String> {
    let peer: SocketAddr = PEER.parse().map_err(|e| format!("{e}"))?;
    let sock = match dial(&peer) {
        Ok(s) => s,
        Err(e) => {
            println!("NONOS spawn proof SKIP tls handshake: {}", crate::local_peer::why(peer, &e));
            return Ok(None);
        }
    };
    let config = config()?;
    let name = ServerName::try_from(HOST).map_err(|e| format!("{e}"))?;
    let conn = ClientConnection::new(config.clone(), name).map_err(|e| format!("client: {e}"))?;
    let mut tls = StreamOwned::new(conn, sock);
    tls.write_all(HELLO).map_err(|e| format!("write: {e}"))?;
    tls.flush().map_err(|e| format!("flush: {e}"))?;
    let mut got = Vec::with_capacity(TOTAL);
    tls.read_to_end(&mut got).map_err(|e| format!("read after {} bytes: {e}", got.len()))?;
    let version = tls.conn.protocol_version();
    let suite = tls.conn.negotiated_cipher_suite().map(|s| s.suite());
    if got.len() != TOTAL {
        return Err(format!("{} bytes, not {TOTAL}", got.len()));
    }
    if let Some(i) = (0..TOTAL).find(|&i| got[i] != ((i * 13 + 5) % 251) as u8) {
        return Err(format!("byte {i} differs"));
    }

    let sock = dial(&peer).map_err(|e| format!("second dial: {e}"))?;
    let other = ServerName::try_from(OTHER).map_err(|e| format!("{e}"))?;
    let conn = ClientConnection::new(config, other).map_err(|e| format!("client: {e}"))?;
    let mut tls = StreamOwned::new(conn, sock);
    match tls.write_all(HELLO).and_then(|_| tls.flush()).and_then(|_| tls.read(&mut [0u8; 1])) {
        Err(e) if is_name_refusal(&e) => {}
        other => return Err(format!("a leaf for {HOST} was accepted for {OTHER}: {other:?}")),
    }
    Ok(Some(format!("{version:?} {suite:?}, {TOTAL} bytes intact; {OTHER} refused")))
}
