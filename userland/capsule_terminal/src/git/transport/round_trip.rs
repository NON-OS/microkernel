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
//! One connection, one request, one response.

extern crate alloc;

use alloc::vec::Vec;

use nonos_git::TransportError;
use nonos_http::parse_response;
use nonos_route_link::RouteStream;
use nonos_tls::exchange;

use super::credential;
use super::https::Https;
use super::io::SocketIo;
use super::with_credential::Sent;

/// What a remote can make the terminal allocate for one request.
///
/// A depth-1 clone of this kernel is a 33 MB pack, so 16 MB refused it before
/// an object was read. Indexing that pack peaks near four times its size,
/// dominated by its largest single object rather than by how many it holds,
/// which is affordable against the memory a capsule has. 64 MB covers the
/// repositories this is meant for and still refuses a remote that decides to
/// send without end.
const MAX_RESPONSE: usize = 64 * 1024 * 1024;

/// Send `request`, with the credential of the transfer once it has one, and
/// hand back the body.
///
/// A 401 asks the keyring, once a transfer, for the credential covering
/// this host and path, and sends the request again with it
/// (with_credential.rs). The header is placed only in a request to the host
/// the transfer is bound to, and sealed only once that host certificate
/// has verified (nonos_tls refuses to seal a request before). No redirect
/// is followed: any status other than 200 ends the request, so a
/// credential never goes to another host.
pub(super) fn round_trip(https: &mut Https, request: Vec<u8>) -> Result<Vec<u8>, TransportError> {
    let mut credential = core::mem::take(&mut https.credential);
    let mut refused = None;
    let (host, path) = (https.remote.host.clone(), https.remote.path.clone());
    let result = credential.send(
        &request,
        &mut refused,
        |bytes| once(https, bytes),
        || credential::authorization(&host, &path),
    );
    https.credential = credential;
    if refused.is_some() {
        https.refused = refused;
    }
    result
}

/// Connect, handshake, send, read: the body of a 200, or the status of
/// anything else.
///
/// The connection goes over the route the transport was made with, the
/// network the person chose. It used to dial the host directly whatever
/// that choice was, so every clone named this machine to the remote and
/// asked for the name of the remote in the clear. A route that is down, or a
/// network that will not carry the connection, is unreachable with its
/// reason kept for the person; nothing tries another way.
///
/// A status other than 200 is not a body, because the error pages of git
/// are valid HTTP and would otherwise be parsed as a pack.
fn once(https: &mut Https, request: &[u8]) -> Sent {
    let stream = match RouteStream::connect(https.route, &https.remote.host, 443) {
        Ok(stream) => stream,
        Err(why) => {
            https.refused = Some(why);
            return Err(TransportError::Unreachable);
        }
    };
    let mut io = SocketIo { stream, patience_ms: https.route.patience_ms() };
    let raw = exchange(&mut io, &https.remote.host, request, https.now, MAX_RESPONSE)
        .map_err(|_| TransportError::Closed)?;
    let response = parse_response(&raw).map_err(|_| TransportError::Malformed)?;
    if response.status != 200 {
        return Ok(Err(response.status));
    }
    Ok(Ok(response.body))
}
