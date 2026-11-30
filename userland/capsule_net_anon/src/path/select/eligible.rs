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

//! Whether a relay may serve a position at all, before weight is considered.

use super::super::relay::{Family, Relay};
use super::super::weights::Position;

pub(super) fn eligible(relay: &Relay, position: Position) -> bool {
    eligible_by(relay, position, |exit| exit.exits_web)
}

/// `eligible`, with `lets_out` judging an exit's policy in place of the web
/// ports: how the exit of a circuit for a stream to another port is drawn.
pub(super) fn eligible_by(
    relay: &Relay,
    position: Position,
    lets_out: impl Fn(&Relay) -> bool,
) -> bool {
    if !relay.usable() || relay.flags.authority {
        return false;
    }
    match position {
        Position::Guard => relay.flags.guard && relay.flags.stable && relay.flags.fast,
        Position::Middle => relay.flags.fast,
        /*
         * An Exit flag says the relay exits somewhere, not that it exits to
         * where the stream is going. The published policy summary is read as
         * well, or a circuit builds all three hops and the stream is refused
         * at the last one, which costs three handshakes to learn.
         */
        Position::Exit => relay.flags.exit && relay.flags.fast && lets_out(relay),
    }
}

/*
 * Two hops in the same /16 are very often the same operator, the same rack, or
 * at least the same transit, and either of those sees both ends of the leg
 * between them. Excluding only the identity would let a path run guard and exit
 * through one datacentre and still look like three hops, which is the one thing
 * three hops is supposed to rule out. Tor draws the same line at a /16 for IPv4,
 * in `addrs_in_same_network_family`.
 */

/*
 * A family is one operator's relays, declared and proved: the authorities
 * publish a family ID only for a relay holding that family's key. Two of them
 * on one path are one operator seeing both ends of it, the same failure as
 * one /16. Tor's path-spec forbids it, and its clients have used family-ids
 * for it since consensus method 35.
 */

/// True when `relay` must not be added to a path already holding `taken`.
pub fn excluded(relay: &Relay, taken: &[Taken]) -> bool {
    taken.iter().any(|t| {
        t.identity == relay.rsa_identity
            || same_16(t.address, relay.address)
            || t.family.shares(&relay.family)
    })
}

/// A hop already committed to the path being drawn.
#[derive(Clone, Copy)]
pub struct Taken {
    pub identity: [u8; 20],
    pub address: [u8; 4],
    /// Its families. `Family::NONE` where only the relay itself and its /16
    /// are to be avoided, as for a guard given up on.
    pub family: Family,
}

impl Taken {
    /// The relay as a hop on the path: itself, its /16 and its families.
    pub fn hop(relay: &Relay) -> Taken {
        Taken { identity: relay.rsa_identity, address: relay.address, family: relay.family }
    }
}

fn same_16(a: [u8; 4], b: [u8; 4]) -> bool {
    a[0] == b[0] && a[1] == b[1]
}
