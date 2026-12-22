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

//! Whether a parsed consensus is admitted: signed, current, and one this
//! client can speak.

use super::document::Consensus;

/*
 * dir-spec: consensus methods 37 and later carry a relay's families only as
 * `family-ids`, the line path selection reads. Below 37 they are carried, in
 * whole or part, by the obsolete `family` line, which this client does not
 * read, so a path drawn from such a consensus could put one family on it
 * twice. The network has been at method 38 since before this client joined
 * it; a consensus below 37 is refused, not used without families.
 */
pub const MIN_METHOD: u64 = 37;

/// Whether a signed consensus is one this client can use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speakable {
    Yes,
    /// Computed with a method below `MIN_METHOD`.
    OldMethod,
    /// Requires a subprotocol version not spoken here; the entry's index on
    /// the `required-client-protocols` line.
    Unmet(usize),
    /// Its `required-client-protocols` line does not parse.
    Malformed,
}

/// What a parsed consensus comes to, decided in this order and no other:
/// its signatures, then its validity window, then whether this client can
/// speak the network it describes. A document that fails an earlier check is
/// never judged by a later one, so an unsigned document can never say this
/// client is too old, and an expired one is stale, never outdated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Admission {
    /// Short of its signature quorum.
    Unsigned,
    /// Signed, but `now` is outside its window.
    Expired,
    /// Signed and current, but not a network this client can use.
    Unspeakable(Speakable),
    Admitted,
}

/// Admit `doc`, whose signatures did (`quorum`) or did not reach the quorum.
pub fn admit(doc: &Consensus, quorum: bool, now: u64) -> Admission {
    if !quorum {
        return Admission::Unsigned;
    }
    if !doc.valid_at(now) {
        return Admission::Expired;
    }
    match doc.speakable() {
        Speakable::Yes => Admission::Admitted,
        other => Admission::Unspeakable(other),
    }
}
