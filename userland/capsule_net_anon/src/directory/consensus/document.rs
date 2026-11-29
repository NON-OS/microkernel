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

//! A parsed consensus: its validity window, its weights and its relays.

extern crate alloc;

use alloc::vec::Vec;

use crate::path::Weights;

use super::entry::Entry;
use super::protocols::Required;
use super::signature::Signature;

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

/// A microdescriptor flavour consensus.
pub struct Consensus {
    pub valid_after: u64,
    pub fresh_until: u64,
    pub valid_until: u64,
    /// The `consensus-method` the authorities computed it with; zero when the
    /// line is missing.
    pub method: u64,
    /// Whether this client speaks everything `required-client-protocols`
    /// names. A consensus without the line requires nothing.
    pub required: Required,
    pub weights: Weights,
    pub entries: Vec<Entry>,
    pub signatures: Vec<Signature>,
    /// The shared random values the HSDir ring is built from
    /// (`shared-rand-current-value`, `shared-rand-previous-value`). `None`
    /// when the authorities published none, and onion lookups then use the
    /// disaster value instead, as a Tor client does.
    pub srv_current: Option<[u8; 32]>,
    pub srv_previous: Option<[u8; 32]>,
    /// The byte range the signatures are computed over, as offsets into the
    /// document this was parsed from.
    pub signed: (usize, usize),
    /// Distinct authorities whose signature over that range verified; set once
    /// the quorum check passes, zero before.
    pub verified_signatures: u8,
}

impl Consensus {
    /// An empty document over a known signed range, for the scan to fill in.
    pub fn empty(signed: (usize, usize)) -> Self {
        Self {
            valid_after: 0,
            fresh_until: 0,
            valid_until: 0,
            method: 0,
            required: Required::Met,
            weights: Weights::default(),
            entries: Vec::new(),
            signatures: Vec::new(),
            srv_current: None,
            srv_previous: None,
            signed,
            verified_signatures: 0,
        }
    }

    /// Whether this client may use the network this document describes.
    /// Asked only of a signed document: an unsigned one must not be able to
    /// switch the network off for this client.
    pub fn speakable(&self) -> Speakable {
        if self.method < MIN_METHOD {
            return Speakable::OldMethod;
        }
        match self.required {
            Required::Met => Speakable::Yes,
            Required::Unmet(entry) => Speakable::Unmet(entry),
            Required::Malformed => Speakable::Malformed,
        }
    }

    /// Whether `now` is inside the document's validity window.
    ///
    pub fn valid_at(&self, now: u64) -> bool {
        now >= self.valid_after && now < self.valid_until
    }
}

/// Whether a newer consensus should be fetched.
///
pub fn is_stale(fresh_until: u64, now: u64) -> bool {
    now >= fresh_until
}
