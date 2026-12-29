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
//! The readiness push as this service runs it: client WATCH, UNWATCH and
//! A socket readiness below this service, for a WATCH to arm from: a
//! tunnel or a loopback, net.core for a TCP stream or a bound UDP
//! port, and what net.core is told to stop watching.

use super::super::fan::token_of;
use crate::clients::watch as core;
use crate::protocol::{E_BAD_KIND, E_NOT_BOUND, E_NOT_CONNECTED, E_NO_TRANSPORT};
use crate::sockets::{Kind, Socket};
use crate::state;

pub(super) fn below(sock: &Socket, interest: u8) -> Result<u8, u16> {
    let token = token_of(sock.key);
    match sock.kind {
        // The level of a tunnel is this service (tunnel/pump.rs tells its rises).
        Kind::Stream if sock.tunnel || sock.looped => Ok(sock.tunnel_level & interest),
        Kind::Stream if sock.transport_handle != 0 => {
            core::watch_tcp(state::tcp(), sock.transport_handle, interest, token)
                .map_err(|_| E_NO_TRANSPORT)
        }
        // Bound here alone: net.core holds no port for it, and a datagram
        // queued for it is told when it comes (loopback/dgram.rs).
        Kind::Datagram if sock.here_only && sock.local.is_some() => {
            Ok(interest & (0x02 | u8::from(crate::loopback::dgram::waiting(sock.key))))
        }
        // A loopback datagram held here is readable, whatever net.core says.
        Kind::Datagram => match sock.local {
            Some(l) => {
                let held = interest & u8::from(crate::loopback::dgram::waiting(sock.key));
                core::watch_udp(state::udp(), l.port, interest, token)
                    .map(|b| b | held)
                    .map_err(|_| E_NO_TRANSPORT)
            }
            None => Err(E_NOT_BOUND),
        },
        Kind::Mixnet => Err(E_BAD_KIND),
        _ => Err(E_NOT_CONNECTED),
    }
}

pub(super) fn unwatch_below(sock: &Socket) {
    let _ = match sock.kind {
        Kind::Stream if sock.transport_handle != 0 => {
            core::unwatch_tcp(state::tcp(), sock.transport_handle)
        }
        Kind::Datagram if sock.here_only => Ok(()),
        Kind::Datagram => match sock.local {
            Some(l) => core::unwatch_udp(state::udp(), l.port),
            None => Ok(()),
        },
        _ => Ok(()),
    };
}
