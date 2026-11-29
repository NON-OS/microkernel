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

//! The subprotocols the network requires of a client, against the ones this
//! client speaks (tor-spec, "Subprotocol versioning").

use crate::directory::lines::args;
use crate::directory::number::decimal;

/// One subprotocol and the versions of it this client speaks, as a bit set:
/// bit `n` is version `n`. Versions past 63 are never spoken.
struct Speaks {
    name: &'static [u8],
    versions: u64,
}

const fn bits(from: u32, to: u32) -> u64 {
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
const SPOKEN: &[Speaks] = &[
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

/// What a `required-client-protocols` line came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Required {
    /// Every version it names is spoken here.
    Met,
    /// It names a version of a subprotocol this client does not speak. The
    /// index is the entry's position on the line, for the trace.
    Unmet(usize),
    /// The line does not parse. Tor treats a malformed protocol list in a
    /// signed consensus as one it cannot meet, and so does this client.
    Malformed,
}

/// Check a `required-client-protocols` line: `Name=v[-v][,v[-v]]...` entries
/// separated by spaces. Every version in every range must be spoken: a range
/// is a requirement for each version in it, not a choice among them.
pub fn required(rest: &[u8]) -> Required {
    for (index, entry) in args(rest).enumerate() {
        let Some(eq) = entry.iter().position(|b| *b == b'=') else {
            return Required::Malformed;
        };
        let (name, list) = (&entry[..eq], &entry[eq + 1..]);
        if name.is_empty() {
            return Required::Malformed;
        }
        let Some(wanted) = versions(list) else {
            return Required::Malformed;
        };
        let spoken = SPOKEN.iter().find(|s| s.name == name).map_or(0, |s| s.versions);
        if wanted & !spoken != 0 {
            return Required::Unmet(index);
        }
    }
    Required::Met
}

/*
 * A version list as a bit set. An empty list asks for nothing and is allowed
 * (Tor writes `Name=` for a subprotocol with no versions). A version past 63
 * cannot be spoken here, so it is kept as a bit no table entry carries rather
 * than dropped: dropping it would read a requirement as met.
 */
fn versions(list: &[u8]) -> Option<u64> {
    const BEYOND: u64 = 1 << 63;
    let mut out = 0u64;
    if list.is_empty() {
        return Some(0);
    }
    for part in list.split(|b| *b == b',') {
        let (low, high) = match part.iter().position(|b| *b == b'-') {
            Some(dash) => (decimal(&part[..dash])?, decimal(&part[dash + 1..])?),
            None => {
                let v = decimal(part)?;
                (v, v)
            }
        };
        if low > high || high > u32::MAX as u64 {
            return None;
        }
        if high >= 63 {
            out |= BEYOND;
        }
        let top = core::cmp::min(high, 62);
        if low <= top {
            out |= bits(low as u32, top as u32);
        }
    }
    Some(out)
}
