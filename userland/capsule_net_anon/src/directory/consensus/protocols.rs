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

use super::spoken::{bits, SPOKEN};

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
