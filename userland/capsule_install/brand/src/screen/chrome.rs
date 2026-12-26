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

//! What every screen carries: the logo, the rail of steps and the keys.

use super::canvas::Canvas;
use super::ink::{put, surface, width, Style};
use super::spots::{key_named, Press};
use super::theme::{ACCENT, DIM, FG, HINT, REFUSED};
use super::wrap::cut;
use crate::{logo, release, text, Face};

/// A key and what it does on this screen.
pub type Key<'a> = (&'a str, &'a str);

/// The logo, and the steps under it: those done in white, the current one
/// in cyan at the heavier weight, those to come dim. Nothing in a window.
pub fn rail<'a>(cv: &mut Canvas, names: impl IntoIterator<Item = &'a str>, current: usize) {
    let l = cv.l;
    if l.rail_step == 0 {
        return;
    }
    let mut fb = surface(cv);
    logo(&mut fb, l.edge, l.logo_y, l.logo_h, FG);
    for (i, name) in names.into_iter().enumerate() {
        let (face, colour) = match i {
            _ if i < current => (Face::Body, FG),
            _ if i == current => (Face::Headline, ACCENT),
            _ => (Face::Body, DIM),
        };
        let y = l.rail_y + i as u32 * l.rail_step;
        text(&mut fb, l.edge, y, name, face, colour, l.rail_px);
    }
}

/// The title of the screen and the line under it, which may name a network
/// and is cut where it would leave the column.
pub fn title(cv: &mut Canvas, title: &str, sub: &str) {
    let l = cv.l;
    put(cv, l.col_x, l.title_y, title, Style::Title, FG);
    let sub = cut(sub, l.col_w, |s| width(&l, s, Style::Body));
    put(cv, l.col_x, l.sub_y, &sub, Style::Body, HINT);
}

/// The keys along the bottom, each name bright and what it does dimmer, and
/// the release at the right where there is room for it.
pub fn keys(cv: &mut Canvas, keys: &[Key], warning: &str) {
    let l = cv.l;
    let mut x = l.edge;
    let line = Style::Hint.step(&l);
    for (key, action) in keys {
        let from = x;
        x = text(&mut surface(cv), x, l.keys_y, key, Face::Headline, FG, l.hint_px) + l.px(10);
        x = put(cv, x, l.keys_y, action, Style::Hint, HINT);
        if let Some(code) = key_named(key) {
            // As far out as half the space to the next key, all round.
            let pad = l.px(20);
            let at = (from.saturating_sub(pad), l.keys_y.saturating_sub(pad));
            cv.spot((at.0, at.1, x + pad - at.0, line + 2 * pad), Press::Key(code));
        }
        x += l.px(40);
    }
    x = put(cv, x, l.keys_y, warning, Style::Hint, REFUSED);
    let release = release();
    let at = l.width.saturating_sub(l.edge + width(&l, &release, Style::Hint));
    if x + l.px(24) <= at {
        put(cv, at, l.keys_y, &release, Style::Hint, HINT);
    }
}
