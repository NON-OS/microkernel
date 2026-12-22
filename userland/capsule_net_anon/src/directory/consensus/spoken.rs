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

//! The subprotocol versions this client speaks, each with what the claim
//! rests on.

/// One subprotocol and the versions of it this client speaks, as a bit set:
/// bit `n` is version `n`. Versions past 63 are never spoken.
pub(super) struct Speaks {
    pub(super) name: &'static [u8],
    pub(super) versions: u64,
}

pub(super) const fn bits(from: u32, to: u32) -> u64 {
    let mut out = 0u64;
    let mut v = from;
    while v <= to {
        out |= 1 << v;
        v += 1;
    }
    out
}

/*
 * What each claim rests on. A version is listed only where the code that
 * version names is here; a subprotocol not listed is one this client does not
 * speak at all, so a consensus requiring it is refused.
 *
 * Cons 1-2: the microdescriptor flavour consensus, ed25519 identities in it.
 * Desc 1-4: Desc names server descriptor features, which a microdescriptor
 *   client meets through the microdescriptors: ed25519 identities are required
 *   (microdesc/parse.rs), an absent onion-key is accepted, and family IDs keep
 *   one family to one place on a path (path/select/eligible.rs).
 * FlowCtrl 1: authenticated circuit SENDMEs (circuit/window.rs). 2, congestion
 *   control, is not implemented.
 * Link 4-5: link/constants.rs LINK_VERSIONS.
 * Microdesc 1-3: ntor keys, ed25519 keys, and no onion-key required.
 * Relay 2-3: ntor over CREATE2 and EXTEND2. 3 asks nothing of a client: the
 *   spec has clients react to it whatever their configuration. 4 (ntor v3) is
 *   not implemented.
 * HSDir 2, HSIntro 4, HSRend 2: the v3 onion service client (manager/onion).
 */
pub(super) const SPOKEN: &[Speaks] = &[
    Speaks { name: b"Cons", versions: bits(1, 2) },
    Speaks { name: b"Desc", versions: bits(1, 4) },
    Speaks { name: b"FlowCtrl", versions: bits(1, 1) },
    Speaks { name: b"HSDir", versions: bits(2, 2) },
    Speaks { name: b"HSIntro", versions: bits(4, 4) },
    Speaks { name: b"HSRend", versions: bits(2, 2) },
    Speaks { name: b"Link", versions: bits(4, 5) },
    Speaks { name: b"Microdesc", versions: bits(1, 3) },
    Speaks { name: b"Relay", versions: bits(2, 3) },
];
