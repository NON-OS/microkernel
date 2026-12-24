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

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::flight::ClientFlight;

/// The ClientHello every caller sends but Tor's link: curl's
/// (`client_hello_common.rs`).
pub fn client_flight(host: &[u8]) -> Option<ClientFlight> {
    flight(host, false)
}

/// The ClientHello of Tor's link to a relay, as it has always been sent
/// (`client_hello.rs`): its relays answer it, and it is not changed without
/// a run against them.
pub fn client_flight_link(host: &[u8]) -> Option<ClientFlight> {
    flight(host, true)
}

/// The private keys are drawn into the boxes of the flight, so no stack copy
/// of either is ever made; a flight dropped on a failure is wiped.
fn flight(host: &[u8], link: bool) -> Option<ClientFlight> {
    let mut flight = ClientFlight {
        record: Vec::new(),
        handshake: Vec::new(),
        private: Box::new([0u8; 32]),
        p256_private: Box::new([0u8; 32]),
    };
    let private = &mut flight.private;
    let mut public = [0u8; 32];
    let mut random = [0u8; 32];
    let mut session = [0u8; 32];
    if nonos_libc::random_fill(&mut private[..]) != private.len() as i64 {
        return None;
    }
    if nonos_libc::random_fill(&mut random[..]) != random.len() as i64 {
        return None;
    }
    if nonos_libc::random_fill(&mut session[..]) != session.len() as i64 {
        return None;
    }
    #[cfg(feature = "inproc-crypto")]
    super::crypto_inproc::x25519_public(private, &mut public);
    #[cfg(not(feature = "inproc-crypto"))]
    if nonos_libc::x25519_public_into(private, &mut public) != 32 {
        return None;
    }
    let p256_public = super::p256_share::generate(&mut flight.p256_private)?;
    flight.handshake = if link {
        super::client_hello::client_hello(host, &random, &session, &public, &p256_public)
    } else {
        super::client_hello_common::client_hello_common(
            host,
            &random,
            &session,
            &public,
            &p256_public,
        )
    };
    flight.record = super::record::handshake_record(&flight.handshake);
    Some(flight)
}
