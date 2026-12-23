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

//! The first screen: what the wallet is, in one line and two sentences
//! that hold on this machine, the wolf, and the three ways in. A wallet
//! starts on the Private side, so the wolf and its name greet it.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{AMBER, GROUND, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::{button, button_h, Style};
use crate::wallet::look::wolf::{extent, fit, wolf};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::State;

const STATEMENT: &str = "Pay without being watched.";
const LEAD: &str = "The keys are made on this computer and never leave it. Private \
    payments are proved here and leave over Tor or Nym.";

pub fn welcome(state: &State, fb: &mut PaintBuffer) {
    hits::clear();
    fb.clear(GROUND);
    let left = px(72);
    plain(fb, left, px(64), Kind::Mark, crate::wallet::state::side::Side::Private.mark());
    let mut y = px(206);
    y += wrapped(fb, left, y, px(470), Kind::Statement, STATEMENT, TEXT);
    y += px(26);
    wrapped(fb, left, y, px(410), Kind::Body, LEAD, SOFT);
    let row = fb.height.saturating_sub(px(72) + button_h());
    /* The wolf in the room right of the words and above the buttons. */
    let (x0, top) = (px(560), px(112));
    let (size, step) = fit(fb.width.saturating_sub(x0 + px(48)), row.saturating_sub(top + px(32)));
    let (w, _) = extent(size, step);
    wolf(fb, fb.width.saturating_sub(px(48) + w), top, size, step);
    if let Some(why) = state.failure {
        let top = row.saturating_sub(px(20) + 2 * line(Kind::Body));
        let used = wrapped(fb, left, top, px(560), Kind::Body, why, AMBER);
        let shut = Rect::new(left, top, px(560), used);
        hits::put(Press::Dismiss, shut);
    }
    let mut x = left;
    let ways = [
        ("Create a wallet", Style::Primary, 0),
        ("Restore from words", Style::Plain, 2),
        ("Import a private key", Style::Plain, 1),
    ];
    for (label, style, n) in ways {
        let r = button(fb, x, row, label, style);
        hits::put(Press::Footer(n), r);
        x += r.w + px(12);
    }
}
