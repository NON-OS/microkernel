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

//! When a socket whose transport refused its close may still be let go. A
//! close that failed kept the socket, so it could be asked again while the
//! transport did not answer. But a transport that restarted, or forgot its
//! table, answers that it holds no such handle, port or session, and holds
//! none ever again: the socket stayed, and every close of it failed. That
//! answer lets the socket go. No crate paths here, so the host proofs mount
//! this file as it is.

/// net.tcp's answer for a handle it does not hold (net.core and the split
/// stack alike).
pub const TCP_NO_SOCKET: u16 = 5;
/// net.udp's answer for a port the caller has not bound.
pub const UDP_NO_PORT: u16 = 5;
/// net.nym's answer for a session the caller does not hold.
pub const NYM_NO_SESSION: u16 = 8;

/// `answer` to a close, with `gone`, the transport's answer that it holds
/// nothing by that name, read as done.
pub fn let_go(answer: Result<(), u16>, gone: u16) -> Result<(), u16> {
    match answer {
        Err(errno) if errno == gone => Ok(()),
        other => other,
    }
}
