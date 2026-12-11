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

//! The order the market is asked about listings in, apart from the asking
//! so the proofs can hold it.

use alloc::vec::Vec;

use nonos_market_proto::Rebuilt;

use super::listing::{Known, Listing};
use super::reviews::shows;
use super::verdict::Verdict;

/// How often the gates are asked again while the bond is read, and how far apart.
pub const RECHECKS: u8 = 6;
pub const RECHECK_MS: u64 = 5_000;
/// How often while the wallet buys a work sale: three minutes of asking.
pub const BUY_RECHECKS: u8 = 36;
/// How often while the trust prompt waits on the person: two minutes.
pub const TRUST_RECHECKS: u8 = 24;

/// Which listing to ask about next, and whether it is the selection: the
/// selection first, until its release and gates are known or its recheck is
/// due at `now_ms`, then the first listing whose description is unasked.
/// None when every answer is held.
pub fn next(listings: &[Listing], selected: Option<usize>, now_ms: u64) -> Option<(usize, bool)> {
    let due = |l: &Listing| !l.known.judged || l.known.recheck_at.is_some_and(|t| now_ms >= t);
    if let Some(at) = selected.filter(|&at| listings.get(at).is_some_and(due)) {
        return Some((at, true));
    }
    listings.iter().position(|l| !l.known.described).map(|at| (at, false))
}

/// Ask the gates again in RECHECK_MS while only the bond or the rebuild is
/// unread, at most RECHECKS times, while the wallet buys a work sale, at most BUY_RECHECKS
/// times, or while the trust prompt waits and the release is not vouched
/// for, at most TRUST_RECHECKS times; never once none of these holds.
pub fn recheck(k: &mut Known, now: u64) {
    let v = k.readiness.map(|r| Verdict::of(&r));
    let buying = k.buying && v == Some(Verdict::ToBuy);
    k.trusting &= !k.vouched;
    k.untrusting &= k.vouched;
    let keyed = k.trusting || k.untrusting;
    let posting = k.posting.as_ref().is_some_and(|p| !shows(k.reviews.as_ref(), p));
    let unread = v == Some(Verdict::Checking) || k.rebuilt == Some(Rebuilt::Unread);
    let checking = unread || buying || keyed || posting;
    let most = match (k.buying, keyed || posting) {
        (true, _) => BUY_RECHECKS,
        (false, true) => TRUST_RECHECKS,
        (false, false) => RECHECKS,
    };
    k.recheck_at = (checking && k.rechecks < most).then(|| now + RECHECK_MS);
    k.rechecks += u8::from(k.recheck_at.is_some());
    k.trusting &= k.recheck_at.is_some();
    k.untrusting &= k.recheck_at.is_some();
    if !posting || k.recheck_at.is_none() {
        k.posting = None;
    }
}

/// Read the reviews again until they show the review the person posted:
/// the prompt waits on a click, so the store cannot know when it lands.
pub fn await_post(k: &mut Known, stars: u8, text: Vec<u8>, now_ms: u64) {
    k.posting = Some((stars, text));
    (k.rechecks, k.recheck_at) = (0, Some(now_ms + RECHECK_MS));
}
