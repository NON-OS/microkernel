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
//! starts on the Private side, so the wolf and its name greet it. While one
//! is being made the same screen says so.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{AMBER, GROUND, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{plain, px, wrapped};
use crate::wallet::look::shapes::{button, button_h, Style};
use crate::wallet::look::wolf::{extent, fit, wolf};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::State;

const STATEMENT: &str = "Pay without being watched.";
const LEAD: &str = "The keys are made on this computer and never leave it. Private \
    payments are proved here and leave over Tor or Nym.";

const MAKING: &str = "Making the words";

pub fn welcome(state: &State, fb: &mut PaintBuffer) {
    if let Some(m) = state.vault.making.filter(|m| m.running) {
        return making(m.seconds, fb);
    }
    let ways = [
        ("Create a wallet", Style::Primary, 0),
        ("Restore from words", Style::Plain, 2),
        ("Import a private key", Style::Plain, 1),
    ];
    let said = state.failure.map(|why| (why, AMBER));
    face(fb, (STATEMENT, LEAD), said, &ways);
}

/// While the keyring looks for the words: how long it has, and a way out.
fn making(seconds: u32, fb: &mut PaintBuffer) {
    let lead = alloc::format!(
        "The keyring draws at random until it finds 24 words that LONEWOLF opens too. That \
         takes seconds, and can take a minute on a slow computer. So far: {seconds} s."
    );
    face(fb, (MAKING, &lead), None, &[("Stop", Style::Plain, 0)]);
}

/// The first screens' one layout: a statement and what it means on the
/// left, the wolf right of them, what was `said`, then the buttons.
pub(super) fn face(
    fb: &mut PaintBuffer,
    (statement, lead): (&str, &str),
    said: Option<(&str, u32)>,
    ways: &[(&str, Style, u8)],
) {
    hits::clear();
    fb.clear(GROUND);
    let left = px(72);
    plain(fb, left, px(64), Kind::Mark, crate::wallet::state::side::Side::Private.mark());
    let mut y = px(206);
    y += wrapped(fb, left, y, px(470), Kind::Statement, statement, TEXT);
    y += px(26);
    /* What was said takes the place of the lead, so at a larger Text size
     * neither runs into the other or into the buttons. */
    if let Some((why, ink)) = said {
        let used = wrapped(fb, left, y, px(470), Kind::Body, why, ink);
        hits::put(Press::Dismiss, Rect::new(left, y, px(470), used));
    } else {
        wrapped(fb, left, y, px(410), Kind::Body, lead, SOFT);
    }
    let row = fb.height.saturating_sub(px(72) + button_h());
    /* The wolf in the room right of the words and above the buttons. */
    let (x0, top) = (px(560), px(112));
    let (size, step) = fit(fb.width.saturating_sub(x0 + px(48)), row.saturating_sub(top + px(32)));
    let (w, _) = extent(size, step);
    wolf(fb, fb.width.saturating_sub(px(48) + w), top, size, step);
    let mut x = left;
    for (label, style, n) in ways {
        let r = button(fb, x, row, label, *style);
        hits::put(Press::Footer(*n), r);
        x += r.w + px(12);
    }
}
