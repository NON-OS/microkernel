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

use super::flight::ClientFlight;
use super::server_context::ServerContext;
use super::server_share::ServerShare;
use super::transcript::Transcript;

/*
 * The one kernel round trip left in the key schedule of a handshake is the X25519
 * agreement. A server that took the P-256 share is answered here, next to
 * the private scalar, as the key schedule already is. Everything after the
 * agreement is hashing and runs here.
 */
pub fn server_keys(client: &ClientFlight, record: &[u8]) -> Option<ServerContext> {
    let (server_hello, used) = first_handshake(record)?;
    let (suite, peer) = super::server_hello::key_share(server_hello)?;
    // RFC 8446 4.1.3: a suite the client did not offer ends the handshake.
    if !offered(&client.handshake, suite) {
        return None;
    }
    let mut shared = [0u8; 32];
    if !agree(client, &peer, &mut shared) {
        super::traffic_keys::wipe(&mut shared);
        return None;
    }
    let mut transcript = Transcript::new(super::digest::Hash::of(suite));
    transcript.push(&client.handshake);
    transcript.push(server_hello);
    // The ECDHE secret recovers every key of the connection: it goes once
    // the schedule has taken what it needs, whatever the schedule made of it.
    let keys = super::schedule::handshake_keys(&shared, &transcript.digest(), suite);
    super::traffic_keys::wipe(&mut shared);
    Some(ServerContext { used, keys: keys?, transcript })
}

/// The ECDHE secret, written into the caller `shared` and never returned
/// by value, so no copy of it is left behind in a frame.
fn agree(client: &ClientFlight, peer: &ServerShare, shared: &mut [u8; 32]) -> bool {
    match peer {
        #[cfg(feature = "inproc-crypto")]
        ServerShare::X25519(key) => {
            super::crypto_inproc::x25519_shared(&client.private, key, shared)
        }
        #[cfg(not(feature = "inproc-crypto"))]
        ServerShare::X25519(key) => {
            nonos_libc::x25519_shared_into(&client.private, key, shared) == 32
        }
        ServerShare::Secp256r1(point) => {
            super::p256_share::shared(&client.p256_private, point, shared)
        }
    }
}

fn first_handshake(record: &[u8]) -> Option<(&[u8], usize)> {
    if record.len() < 9 || record[0] != super::constants::TLS_HANDSHAKE {
        return None;
    }
    let len = u16::from_be_bytes([record[3], record[4]]) as usize;
    let msg = super::read::slice(record, 5, len)?;
    if msg.first() == Some(&2) {
        Some((msg, 5 + len))
    } else {
        None
    }
}

/// Whether the ClientHello `hello` offered `suite`.
pub(super) fn offered(hello: &[u8], suite: u16) -> bool {
    let read = |at: usize| super::read::u16_at(hello, at);
    let Some(&sid) = hello.get(4 + 2 + 32) else { return false };
    let at = 4 + 2 + 32 + 1 + sid as usize;
    let Some(len) = read(at) else { return false };
    (0..len as usize / 2).any(|i| read(at + 2 + 2 * i) == Some(suite))
}
