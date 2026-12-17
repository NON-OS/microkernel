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

//! The headline of the selected listing: what happened once the person asked,
//! else the market verdict, and the colour it is said in.

use alloc::vec::Vec;

use nonos_market_proto::installed_line;

use super::headline_failed::with_detail;
use crate::store::gate_by::By;
use crate::store::listing::Listing;
use crate::store::market::Readiness;
use crate::store::next_step::refused_uninstall;
use crate::store::progress::Progress;
use crate::store::progress_text::waiting_behind;
use crate::store::reasons::reason;
use crate::store::route_offer::progress_line;
use crate::store::state::State;
use crate::store::tone::Tone;
use crate::store::verdict::Verdict;

pub(super) fn headline(state: &State, listing: &Listing, r: &Readiness) -> (Vec<u8>, Tone) {
    let v = Verdict::of(r);
    let checking = listing.known.recheck_at.is_some();
    let hue = match v {
        Verdict::Ready => Tone::Ok,
        Verdict::Installed | Verdict::ToBuy => Tone::Accent,
        Verdict::Checking if checking => Tone::Accent,
        Verdict::Checking | Verdict::Blocked => Tone::Danger,
    };
    /* A blocked listing says which gate stopped it. */
    let by = By::of(&listing.id, listing.known.vouched);
    let said = match v {
        Verdict::Checking | Verdict::Blocked => reason(r, checking, by).unwrap_or(v.sentence()),
        _ => v.sentence(),
    };
    /*
     * Once the person has asked, what happened is the headline. Installed
     * says where it is held (`installed_line`): never "kept" for what goes.
     */
    let (line, tone) = match listing.progress {
        Progress::Installed => (installed_line(&listing.id).as_bytes(), Tone::Ok),
        p if refused_uninstall(p, listing.removing) => {
            (&b"The system would not start the uninstall; press u to ask again"[..], Tone::Danger)
        }
        p => p.sentence().unwrap_or((said, hue)),
    };
    /* While the model of a tier comes, the line of the fetcher is the headline. */
    let fetching = state.fetch_of(listing).map(|s| progress_line(&s));
    /* Queued behind another install: which, and how far it has got. */
    let behind = (listing.progress == Progress::Queued)
        .then(|| state.ahead_of(listing))
        .flatten()
        .map(|ahead| {
            let how = state.fetch_of(ahead).map(|s| progress_line(&s));
            waiting_behind(&ahead.name, how.as_deref())
        });
    match (fetching, behind) {
        (Some(said), _) => (said.into_bytes(), Tone::Accent),
        (None, Some(said)) => (said, Tone::Muted),
        (None, None) => (with_detail(listing, line), tone),
    }
}
