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

//! Why a datagram to the echo on the host of QEMU (10.0.2.2) was not sent.
//! Off Direct, net.sockets refuses the connect of a datagram socket, which
//! send_to makes first, with NO_TRANSPORT, ENOTCONN on a connect
//! (abi/services.toml, sockets.status): neither Tor nor Nym carries a
//! datagram (capsule_net_sockets addr_route.rs), and no datagram leaves in
//! the clear off Direct. That refusal is by design and answered at once, so
//! a check meeting it says SKIP and why, as the TCP checks do
//! (local_peer.rs); a NotConnected that took AT_ONCE or longer is not it.
//! Off Direct net.core binds no UDP port either, as one takes datagrams in
//! from anyone in the clear, and std says so on the bind as
//! PermissionDenied (EACCES, abi/services.toml): a SKIP too, where any
//! other failure of the bind fails the check. Pure, so std_pal_proofs holds
//! it.

use std::io::{Error, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

/// How soon the refusal of the route comes: it waits on no network.
pub const AT_ONCE: Duration = Duration::from_secs(1);

/// What a check that sends datagrams found.
#[derive(Debug, PartialEq, Eq)]
pub enum Checked {
    Pass(String),
    Skip(String),
}

/// The SKIP reason for a send_to `peer` that failed with `e` after `took`,
/// or None when that is not the refusal of the route.
pub fn refused(peer: SocketAddr, e: &Error, took: Duration) -> Option<String> {
    (e.kind() == ErrorKind::NotConnected && took < AT_ONCE).then(|| {
        format!(
            "off Direct, datagram to {peer}: neither Tor nor Nym carries UDP; send_to refused ENOTCONN in {} ms",
            took.as_millis()
        )
    })
}

/// The check `send` makes of a send_to `peer`: Ok when it was sent, else
/// the Skip of a refused route or the error that fails the check.
pub fn sent(
    peer: SocketAddr,
    send: impl FnOnce() -> std::io::Result<usize>,
) -> Result<(), Result<Checked, String>> {
    let began = std::time::Instant::now();
    match send() {
        Ok(_) => Ok(()),
        Err(e) => Err(refused(peer, &e, began.elapsed())
            .map(Checked::Skip)
            .ok_or(format!("send_to: {e:?}"))),
    }
}

/// The SKIP reason for a bind that failed with `e`, or None when that is
/// not the refusal of the route.
pub fn bind_refused(e: &Error) -> Option<String> {
    (e.kind() == ErrorKind::PermissionDenied).then(|| {
        "off Direct, no UDP port is bound, as one takes datagrams in the clear; bind refused EACCES"
            .to_string()
    })
}

/// The check `bind` makes: what it bound, else the Skip of a refused route
/// or the error that fails the check.
pub fn bound<T>(bind: impl FnOnce() -> std::io::Result<T>) -> Result<T, Result<Checked, String>> {
    bind().map_err(|e| bind_refused(&e).map(Checked::Skip).ok_or(format!("bind: {e:?}")))
}
