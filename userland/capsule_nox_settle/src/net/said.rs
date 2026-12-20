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

//! A failed RPC exchange, said on the debug line, which only a development
//! image lets this capsule write: the step that failed and its kind, never
//! the host, an address or the request. A read that ends in EIO says why.

use alloc::format;

use nonos_tls::SessionError;

fn say(line: &str) {
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(line.as_bytes());
}

/// No stream was opened on the route: `why` is the reason of the route.
pub(super) fn no_stream(why: &str) {
    say(&format!("[nox_settle] rpc: no stream: {why}\n"));
}

/// The TLS session ended with `e` before an answer.
pub(super) fn tls(e: SessionError) {
    let kind = match e {
        SessionError::Init => "no client hello",
        SessionError::Io => "the socket failed",
        SessionError::TooSlow => "too slow",
        SessionError::Handshake => "the handshake never completed",
        SessionError::Certificate => "the chain did not verify",
        SessionError::TooLarge => "too large",
        SessionError::RetryUnsupported => "no shared group",
        SessionError::PeerAlert(a) => return say(&format!("[nox_settle] rpc: tls: alert {a}\n")),
    };
    say(&format!("[nox_settle] rpc: tls: {kind}\n"));
}

/// The answer was not a 200 with a whole body.
pub(super) fn not_ok() {
    say("[nox_settle] rpc: the answer was not a whole 200\n");
}
