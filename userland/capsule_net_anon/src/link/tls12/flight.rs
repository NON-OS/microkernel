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

//! Reading the server's first flight in its one allowed order:
//! ServerHello, Certificate, ServerKeyExchange, an optional
//! CertificateRequest, ServerHelloDone. Anything else, in any other place,
//! ends the handshake.

extern crate alloc;

use alloc::vec::Vec;

use nonos_tls::Io;

use super::alert::description;
use super::constants::*;
use super::error::Tls12Error;
use super::gather::gather;
use super::messages::Messages;
use super::record::take;
use super::server::{certificate, certificate_request, key_exchange, server_hello, ServerHello};
use super::ske_verify::verify;

pub struct Flight {
    pub hello: ServerHello,
    pub leaf: Vec<u8>,
    pub point: [u8; 65],
    pub cert_request: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Want {
    Hello,
    Certificate,
    KeyExchange,
    RequestOrDone,
    Done,
}

/// The next handshake message from the server, reading records as needed.
/// Only handshake records may arrive before ChangeCipherSpec; an alert
/// ends the handshake with its description.
pub fn next_message<S: Io>(
    io: &mut S,
    buf: &mut Vec<u8>,
    msgs: &mut Messages,
    hello: bool,
) -> Result<Vec<u8>, Tls12Error> {
    loop {
        if let Some(message) = msgs.next()? {
            return Ok(message);
        }
        match take(buf, hello)? {
            Some((CT_HANDSHAKE, body)) => msgs.push(&body)?,
            Some((CT_ALERT, body)) => return Err(Tls12Error::PeerAlert(description(&body)?)),
            Some(_) => return Err(Tls12Error::Unexpected),
            None => gather(io, buf)?,
        }
    }
}

pub fn read<S: Io>(
    io: &mut S,
    buf: &mut Vec<u8>,
    transcript: &mut Vec<u8>,
    client_random: &[u8; 32],
) -> Result<Flight, Tls12Error> {
    let mut msgs = Messages::default();
    let mut want = Want::Hello;
    let mut hello = None;
    let mut leaf = None;
    let mut point = None;
    let mut cert_request = false;
    while want != Want::Done {
        let message = next_message(io, buf, &mut msgs, want == Want::Hello)?;
        let (kind, body) = (message[0], &message[4..]);
        want = match (want, kind) {
            (Want::Hello, HS_SERVER_HELLO) => {
                hello = Some(server_hello(body)?);
                Want::Certificate
            }
            (Want::Certificate, HS_CERTIFICATE) => {
                leaf = Some(certificate(body)?);
                Want::KeyExchange
            }
            (Want::KeyExchange, HS_SERVER_KEY_EXCHANGE) => {
                let (Some(h), Some(l)) = (hello.as_ref(), leaf.as_ref()) else {
                    return Err(Tls12Error::Unexpected);
                };
                let ske = key_exchange(body)?;
                verify(l, client_random, &h.random, &ske)?;
                point = Some(ske.point);
                Want::RequestOrDone
            }
            (Want::RequestOrDone, HS_CERTIFICATE_REQUEST) if !cert_request => {
                certificate_request(body)?;
                cert_request = true;
                Want::RequestOrDone
            }
            (Want::RequestOrDone, HS_SERVER_HELLO_DONE) if body.is_empty() => Want::Done,
            _ => return Err(Tls12Error::Unexpected),
        };
        transcript.extend_from_slice(&message);
    }
    if !msgs.is_empty() {
        return Err(Tls12Error::Unexpected);
    }
    match (hello, leaf, point) {
        (Some(hello), Some(leaf), Some(point)) => Ok(Flight { hello, leaf, point, cert_request }),
        _ => Err(Tls12Error::Unexpected),
    }
}
