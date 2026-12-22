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

//! What one authority's consensus comes to: parsed, its signatures counted
//! against the certificates held, then admitted in admit's order.

use crate::directory::consensus::{admit, parse, Admission, Speakable, MIN_METHOD};
use crate::directory::verify::AuthorityCert;
use crate::trace;

use super::dir_consensus::Fetched;

/// The consensus `body` an authority served, judged against `certs` at `now`.
pub(super) fn verified(body: &[u8], certs: &[(usize, AuthorityCert)], now: u64) -> Fetched {
    let Some(doc) = parse(body) else {
        /* With the length, so a consensus that inflated to a few hundred bytes
         * is told apart from one that inflated to a megabyte. */
        trace::say_num(b"consensus parse failed, inflated bytes", body.len() as u64);
        return Fetched::Nothing;
    };
    /*
     * Signatures before the window, deliberately. Checked the other way round, a
     * document rejected for its dates could be a forgery or could be this
     * machine's clock, and those need different answers.
     */
    let Some(count) = super::dir_quorum::signed(&doc, body, certs) else {
        let missing = super::dir_quorum::unheld_in(&doc, certs);
        return if missing.is_empty() { Fetched::Nothing } else { Fetched::Unheld(missing) };
    };
    let mut doc = doc;
    doc.verified_signatures = u8::try_from(count).unwrap_or(u8::MAX);
    /*
     * Only a signed document gets to say this client is too old: an unsigned
     * one could otherwise switch the network off for it. Tor's own client
     * stops at that point; this one stops using the network and asks again
     * later, so an authorities' mistake that is put right is put right here.
     * The order is admit's (directory/consensus/admission.rs).
     */
    match admit(&doc, true, now) {
        Admission::Admitted => Fetched::Doc(doc),
        Admission::Unsigned => Fetched::Nothing,
        Admission::Expired => {
            trace::say(b"signed consensus outside its window, check the clock");
            trace::say_two(b"now against valid-after", now, doc.valid_after);
            Fetched::Expired
        }
        Admission::Unspeakable(Speakable::OldMethod) => {
            trace::say_two(b"consensus method below the family-ids floor", doc.method, MIN_METHOD);
            Fetched::Outdated
        }
        Admission::Unspeakable(Speakable::Unmet(entry)) => {
            trace::say_num(b"network requires a protocol not spoken here, entry", entry as u64);
            Fetched::Outdated
        }
        Admission::Unspeakable(Speakable::Malformed) => {
            trace::say(b"signed consensus has a malformed required-client-protocols line");
            Fetched::Outdated
        }
        Admission::Unspeakable(Speakable::Yes) => Fetched::Doc(doc),
    }
}
