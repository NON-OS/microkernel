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

//! The rules of the listener gate on one fuzz input, for net_listen: listening,
//! accepting, connecting and the staying of a held connection, each against the
//! network choice as route_choice maps the stored byte in this build.

use crate::{gate, route_choice};
use nonos_policy_proto::route;

pub fn gate_holds(b: &[u8]) {
    let sender = u32::from(b[0] % 4);
    let sockets = (b[1] % 5 != 0).then_some(u32::from(b[1] % 4));
    let stored = (b[2] % 5 != 0).then(|| b[2] % 5 - 1);
    // Direct only where it is stored and the build carries it; a build without
    // it reads a stored Direct as Nym and says why.
    let direct = cfg!(feature = "direct-route") && stored == Some(route::DIRECT);
    let got = route_choice::choice(stored);
    let not_built = !direct && stored == Some(route::DIRECT);
    assert_eq!(got.how == route_choice::How::NotBuilt, not_built);
    let chosen = got.choice;
    let want = direct && sockets.is_some_and(|p| p != 0 && p == sender);
    assert_eq!(gate::listen_allowed(sender, sockets, chosen), want);
    assert_eq!(gate::listeners_may_stay(chosen), direct);
    assert_eq!(gate::accept_allowed(chosen), direct);
    assert_eq!(gate::passive_may_stay(chosen), direct);
    // Off Direct only the transport of the chosen route is named: net.nym on
    // Nym, net.anon on Tor.
    let (nym, anon) = (sockets, Some(u32::from(b[0] % 4)));
    let named = if direct {
        [nym, anon]
    } else if chosen == route_choice::Choice::Tor {
        [None, anon]
    } else {
        [nym, None]
    };
    assert_eq!(gate::carrier(chosen, nym, anon), named);
    // A connect: anyone on Direct, else only the transports named.
    let transports = [sockets, None];
    let via = sockets.is_some_and(|p| p != 0 && p == sender);
    assert_eq!(gate::connect_allowed(sender, &transports, chosen), direct || via);
    // Off the dev-mirror build, any address and port is the same connect.
    let remote = smoltcp::wire::IpAddress::v4(b[0], b[1], b[2], b[0] ^ b[2]);
    let port = u16::from_le_bytes([b[1], b[2]]);
    assert_eq!(gate::connect_allowed_to(sender, &transports, chosen, remote, port), direct || via);
    // A held connection stays as its route allows; a stored choice reads back as itself.
    assert_eq!(gate::conn_may_stay(sender, true, &transports, chosen), direct);
    assert_eq!(gate::conn_may_stay(sender, false, &transports, chosen), direct || via);
    assert_eq!(route_choice::Choice::from_known(chosen.byte()), Some(chosen));
}
