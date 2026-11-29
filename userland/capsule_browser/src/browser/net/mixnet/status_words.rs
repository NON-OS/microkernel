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

//! The words the status line builds from: a network's name, what it is doing
//! at a step, and why Tor said it is unavailable.

use super::super::choice::Network;

/// What the network calls itself in a sentence.
pub(super) fn name(net: Network) -> &'static str {
    match net {
        Network::Nym => "Nym",
        Network::Tor => "Tor",
        Network::Direct => "The direct network",
    }
}

/// Why Tor said it is unavailable, in words (capsule_net_anon Why).
pub fn unavailable_because(why: u8) -> &'static str {
    match why {
        1 => "this machine has no network",
        2 => "no directory authority answered",
        3 => "the directory it was served could not be verified",
        4 => "the network requires a newer version of NONOS",
        5 => "no guard relay could be reached",
        6 => "its directory has expired and no newer one could be fetched",
        7 => "no path through its relays can be drawn",
        _ => "for a reason this browser does not know",
    }
}

/// What the network is doing at `step`, as each proxy counts its steps.
pub(super) fn doing(net: Network, step: u8) -> &'static str {
    match (net, step) {
        (Network::Tor, 1) => "fetching the directory authorities' keys",
        (Network::Tor, 2) => "fetching the list of relays",
        (Network::Tor, 3) => "fetching the relays' descriptors",
        (Network::Tor, 4) => "connecting to its guard relay",
        (Network::Tor, _) => "building its circuit",
        (Network::Nym, 1) => "waiting for net.nym to start",
        (Network::Nym, 3) => "trying another exit",
        (_, _) => "opening its mixnet session",
    }
}
