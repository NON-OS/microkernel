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

//! A release's attest under review: every row it signs, the digest the
//! keyring will sign, the account that signs and the Bond that relies on
//! it, then Sign the attest, lit only once the rows are there and the
//! guard is armed (arm::gate::greyed).

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::click_attest::{bond_here, review_under};
use super::review_rows::rows;
use crate::wallet::arm::gate::greyed;
use crate::wallet::publisher::AttestReview;
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::side::pinned::Pinned;
use crate::wallet::screen::side::review_call::{review_call, Call, STOPPED};
use crate::wallet::state::State;

const LEAD: &str = "Anyone who installs this release relies on this attest, and the Bond \
     slashes a second, different one. Sign it only if every row is yours.";
/* The row that names the Bond, which stands over the buttons. */
const RELIES: &str = "relied on by";

pub fn show(state: &State, i: usize, fb: &mut PaintBuffer) {
    match bond_here() {
        Ok(bond) => show_under(state, i, &bond, fb),
        Err(why) => draw(state, Err(why), fb),
    }
}

/// The review of release `i` relied on by the Bond at `bond`.
pub fn show_under(state: &State, i: usize, bond: &[u8; 20], fb: &mut PaintBuffer) {
    draw(state, review_under(state, i, bond), fb);
}

fn draw(state: &State, review: Result<AttestReview, &'static str>, fb: &mut PaintBuffer) {
    let same = review.as_ref().ok().map(|r| r.digest) == state.publisher.attest_digest;
    let sign = review.is_ok() && same && !greyed(state, Press::Footer(0));
    let bond = |r: &[(&str, String)]| r.iter().find(|(n, _)| *n == RELIES).map(|r| r.1.clone());
    let pinned = review.as_ref().ok().map(|r| Pinned {
        amount: String::from("nothing is sent"),
        to: bond(&r.rows).unwrap_or_default(),
        most: String::from("no fee; the bond, if a different one is signed too"),
        dear: None,
    });
    let call = Call {
        title: "Review the attest",
        lead: &[if review.is_ok() { LEAD } else { "" }],
        stop: review.as_ref().err().map(|why| (STOPPED, *why)),
        pinned,
        rows: review.as_ref().map_or_else(|_| Default::default(), |r| rows(&r.rows)),
        sign: Some(("Hold to sign the attest", Press::Footer(0), sign)),
        back: ("Cancel", Press::Footer(1), true),
    };
    review_call(state, fb, &call);
}
