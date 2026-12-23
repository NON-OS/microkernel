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

//! The review of a call that is signed by a press once the screen is armed
//! (arm/): staking, the shield service, a publisher's transaction, a
//! purchase. Its rows scroll in the box of every review, and the amount,
//! the receiver and the cost stand over the buttons (pinned.rs).

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::actions::actions;
use super::notice::notice;
use super::pinned::Pinned;
use super::review_box::{review_box, signed, Room, Row};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::hits::Press;
use crate::wallet::send::hold::Hold;
use crate::wallet::state::State;

/// The head of a notice that says why nothing can be signed.
pub const STOPPED: &str = "Stopped before signing";

/// A button of the review: its words, its press, and whether it takes it.
pub type Act<'a> = (&'a str, Press, bool);

pub struct Call<'a> {
    pub title: &'a str,
    /// What it does, in a sentence or two under the title.
    pub lead: &'a [&'a str],
    /// A notice over the rows: its head and what it says.
    pub stop: Option<(&'a str, &'a str)>,
    pub pinned: Option<Pinned>,
    pub rows: Vec<Row>,
    /// The button that signs, off until the three have been seen.
    pub sign: Option<Act<'a>>,
    pub back: Act<'a>,
}

pub fn review_call(state: &State, fb: &mut PaintBuffer, r: &Call) {
    let c = super::frame::begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, r.title);
    let mut y = c.y + line(Kind::Title) + px(6);
    for text in r.lead.iter().filter(|t| !t.is_empty()) {
        y += wrapped(fb, c.x, y, c.w, Kind::Sub, text, crate::wallet::look::ink::SUB) + px(10);
    }
    y = super::stops::stops(state, fb, c.x, y + px(10), c.w);
    if let Some((head, why)) = r.stop {
        y = notice(fb, c.x, y, c.w, head, why) + px(20);
    }
    let still = r.pinned.as_ref();
    y = still.map_or(y, |p| p.first(fb, c, y));
    if !r.rows.is_empty() {
        let bottom = still.map_or(c.y + c.h, |p| p.bottom(c));
        /* Sent or ended, nothing is left to sign, so nothing is said of it. */
        let status = r.sign.map_or("", |_| signed(Hold::default()));
        let amount = still.map_or("", |p| &p.amount);
        review_box(fb, &Room { x: c.x, y, w: c.w, bottom }, amount, status, &r.rows);
    }
    if let Some(p) = still {
        p.foot(fb, c);
    }
    let style = |primary: bool, on: bool| match (on, primary) {
        (false, _) => Style::Off,
        (true, true) => Style::Primary,
        (true, false) => Style::Plain,
    };
    let sign = r.sign.map(|(s, press, on)| (s, style(true, on && !super::pinned::waits()), press));
    let back = (r.back.0, style(false, r.back.2), r.back.1);
    let buttons: Vec<_> = sign.into_iter().chain([back]).collect();
    actions(fb, c, &buttons, &[("Esc", "Back")]);
}
