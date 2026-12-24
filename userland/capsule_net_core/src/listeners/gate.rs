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

//! Who may open a listener on net.core `net.tcp`: net.sockets alone, and
//! only while the user has chosen the Direct route. Any capsule holding
//! Network can reach `net.tcp`, so this is checked here and not left to
//! net.sockets' own check.

use super::lane_exempt::lane_exempt;
use crate::route_choice::Choice;

/// `sockets_pid` is net.sockets' pid as the service registry gave it;
/// `chosen` is the choice of the person as nonos_route_choice maps it.
pub fn listen_allowed(sender_pid: u32, sockets_pid: Option<u32>, chosen: Choice) -> bool {
    sockets_pid.is_some_and(|pid| pid != 0 && pid == sender_pid) && chosen.is_direct()
}

/// Whether listeners already open may stay: only while Direct is chosen.
pub fn listeners_may_stay(chosen: Choice) -> bool {
    chosen.is_direct()
}

/// Whether an ACCEPT may hand out a connection a listener took: only while
/// Direct is still chosen. The reap closes listeners off the Direct route
/// only every two seconds, so ACCEPT asks the route itself before it hands
/// a clearnet connection to anyone.
pub fn accept_allowed(chosen: Choice) -> bool {
    listeners_may_stay(chosen)
}

/// Whether connections a listener took may stay open: only while Direct is
/// chosen. A session accepted on the Direct route does not go on in the
/// clear once the user chooses another route.
pub fn passive_may_stay(chosen: Choice) -> bool {
    listeners_may_stay(chosen)
}

/// Whether a connection held by `owner_pid` may go on sending and reading:
/// one a listener took (`passive`) only while Direct is chosen, and one the
/// client opened itself only while it still may connect (connect_allowed).
/// A direct connection opened on Direct does not go on in the clear once the
/// person chooses another route: it is reset, never carried another way.
pub fn conn_may_stay(
    owner_pid: u32,
    passive: bool,
    transports: &[Option<u32>],
    chosen: Choice,
) -> bool {
    if passive {
        return passive_may_stay(chosen);
    }
    connect_allowed(owner_pid, transports, chosen)
}

/// The transport that carries the route `chosen`, of net.nym (`nym`) and
/// net.anon (`anon`) as the service registry gave their pids: net.nym on
/// Nym and net.anon on Tor, and the other none, so a transport the person
/// did not choose opens no connection and sends no datagram. On Direct
/// anyone may connect, and both are named.
pub fn carrier(chosen: Choice, nym: Option<u32>, anon: Option<u32>) -> [Option<u32>; 2] {
    if chosen.is_direct() {
        [nym, anon]
    } else if chosen == Choice::Tor {
        [None, anon]
    } else {
        [nym, None]
    }
}

/// Whether `sender_pid` may open a connection or send a datagram to an
/// address it names: anyone while the user has chosen the Direct route, and
/// otherwise only the transport that carries it (`transports`, as `carrier`
/// names it), whose own traffic to its entry nodes is how the chosen route
/// is carried. Any
/// capsule holding Network can reach `net.tcp` and `net.udp`, so the route
/// the user chose is enforced here and not left to the client library.
/// Written as a plain loop so the extraction takes it as it stands.
pub fn connect_allowed(sender_pid: u32, transports: &[Option<u32>], chosen: Choice) -> bool {
    if chosen.is_direct() {
        return true;
    }
    let mut i = 0;
    while i < transports.len() {
        if let Some(pid) = transports[i] {
            if pid != 0 && pid == sender_pid {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// The same, for a connection to `remote` on `port`: a destination of the
/// development lanes (lane_exempt.rs) is reached on any route.
pub fn connect_allowed_to(
    sender_pid: u32,
    transports: &[Option<u32>],
    chosen: Choice,
    remote: smoltcp::wire::IpAddress,
    port: u16,
) -> bool {
    lane_exempt(remote, port) || connect_allowed(sender_pid, transports, chosen)
}

/// conn_may_stay for a connection whose far end is `remote`: one the client
/// opened to a destination of the development lanes stays on any route, as
/// it was let open on any route; every other is held to conn_may_stay.
pub fn conn_may_stay_to(
    owner_pid: u32,
    passive: bool,
    transports: &[Option<u32>],
    chosen: Choice,
    remote: Option<(smoltcp::wire::IpAddress, u16)>,
) -> bool {
    let exempt = !passive && remote.is_some_and(|(addr, port)| lane_exempt(addr, port));
    exempt || conn_may_stay(owner_pid, passive, transports, chosen)
}
