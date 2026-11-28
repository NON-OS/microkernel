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
//! One listing, drawn as a card: the toolkit's `Card` is the box, and the
//! tile, the two lines and the controls are drawn inside it.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Rect};

use crate::status_wire::Status;
use crate::store::listing::Listing;
use crate::store::progress::Progress;
use crate::store::state::State;

use super::bytes::as_str;
use super::geometry::{action_rect, remove_rect};
use super::hover_look::{look, pointed};
use super::metrics::metrics;
use super::target::Target;

#[path = "card_button.rs"]
mod card_button;
#[path = "card_subtitle.rs"]
mod card_subtitle;
#[path = "card_tile.rs"]
mod card_tile;

use card_button::{action, remove};
use card_subtitle::subtitle;
use card_tile::tile;

/// How far below a card's top its name starts, in logical pixels.
const NAME_TOP: u32 = 12;

/// The card at `at` in the visible list. The keyboard cursor's card draws
/// the focus ring, and the card and its buttons draw the pointer's hover and
/// press.
pub fn paint(
    fb: &mut PaintBuffer,
    l: &Listing,
    fetch: Option<Status>,
    (x, y, w): (u32, u32, u32),
    (state, at): (&State, usize),
) {
    let (r, m, s) = (roles(), metrics(), scale());
    let card = look(state, |t| t.on_card(at), at == state.cursor);
    Card::new().state(card).draw(fb, Rect { x, y, w, h: m.card_h });

    tile(fb, l, x + m.card_pad, y);

    let text_x = x + m.card_pad + m.tile + m.tile_gap;
    text::left(fb, text_x, (y + s.px(NAME_TOP)) as i32, as_str(&l.name), r.text, m.name_px);
    let installed = l.progress == Progress::Installed;
    let controls = if installed { remove_rect(x, y, w).0 } else { action_rect(x, y, w).0 };
    subtitle(fb, l, fetch, (text_x, y), controls.saturating_sub(text_x + m.card_pad / 2));

    action(fb, l, action_rect(x, y, w), pointed(state, |t| t == Target::Action(at)));
    if installed {
        remove(fb, remove_rect(x, y, w), pointed(state, |t| t == Target::Remove(at)));
    }
}
