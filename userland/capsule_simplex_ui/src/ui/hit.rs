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

//! Where the list's rows and keys and the compose line stand, for the paint
//! and for a press of the pointer alike, so a press lands on what is drawn
//! under it.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::measure_ttf;

use super::fit::{pack, wrap};
use super::metrics::{small_px, title_px, Metrics, COMPOSE_H, HEADER_H, PAD, ROW_H, SMALL_LINE};
use super::sheet::{card_at, inside as card_inside};
use crate::model::begin::WAYS;
use crate::model::focus::{Focus, Key};
use crate::model::says::KEYS;
use crate::model::screen::Screen;
use crate::model::state::Model;

/// What stands between two keys on a line.
pub const KEY_GAP: &str = "  ";

/// The keys under the list, on whole lines: the top of the first line, the
/// line height and the top of the band they stand in.
pub struct Foot {
    pub lines: Vec<String>,
    pub y: u32,
    pub line_h: u32,
    pub band: u32,
}

pub fn foot(m: Metrics, w: u32, h: u32) -> Foot {
    let lines = pack(&KEYS, KEY_GAP, small_px(), w.saturating_sub(2 * m.px(PAD)));
    let line_h = m.px(SMALL_LINE);
    let below = (lines.len() as u32).saturating_sub(1) * line_h;
    let y = h.saturating_sub(m.px(PAD) + m.px(14) + below);
    Foot { lines, y, line_h, band: y.saturating_sub(m.px(8)) }
}

/// The chats the list shows, each with the top of its row: the selected
/// one kept in view.
pub fn rows(model: &Model, m: Metrics, w: u32, h: u32) -> Vec<(usize, u32)> {
    let (top, row_h) = (m.px(HEADER_H), m.px(ROW_H).max(1));
    let fit = (foot(m, w, h).band.saturating_sub(top) / row_h) as usize;
    let shown = model.visible();
    let here = model.selected.and_then(|s| model.find(s));
    let pos = here.and_then(|i| shown.iter().position(|&s| s == i));
    let first = pos.map_or(0, |s| (s + 1).saturating_sub(fit));
    let on_screen = shown.iter().skip(first).take(fit);
    on_screen.enumerate().map(|(n, &i)| (i, top + n as u32 * row_h)).collect()
}

/// What the right pane holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Name,
    Core,
    Connect,
    Panel,
    Chat,
}

pub fn pane(model: &Model, screen: Screen) -> Pane {
    let waiting = model.chats.is_empty() || matches!(screen, Screen::Stopped(_));
    match (&model.panel, model.focus) {
        (_, Focus::Name | Focus::Named) => Pane::Name,
        _ if screen != Screen::Chats && waiting => Pane::Core,
        (_, Focus::Link) => Pane::Connect,
        (Some(_), _) => Pane::Panel,
        _ => Pane::Chat,
    }
}

/// Where the compose line is in a right pane from `x`, `w` wide.
pub fn compose_at(m: Metrics, x: u32, w: u32, h: u32) -> (u32, u32, u32, u32) {
    let pad = m.px(PAD);
    let y = h.saturating_sub(pad + m.px(COMPOSE_H));
    (x + pad, y, w.saturating_sub(2 * pad), m.px(COMPOSE_H))
}

/// A way to begin's row: its height, the space between two, and the widest
/// a row is drawn.
pub const WAY_H: u32 = 48;
pub const WAY_GAP: u32 = 10;
pub const WAY_MAX_W: u32 = 560;

/// A line of the words above the ways to begin, and the space under them.
pub const WAYS_WORDS_H: u32 = 24;
pub const WAYS_WORDS_GAP: u32 = 16;

/// The words above the ways to begin, wrapped to the card in a right pane
/// `w` wide: every line is drawn, so the card makes room for each.
pub fn ways_words(m: Metrics, w: u32, words: &str) -> Vec<String> {
    let (_, _, inner) = card_inside(m, card_at(m, 0, w, 0, 0));
    wrap(words, title_px(), inner.min(m.px(WAY_MAX_W)))
}

/// The card the ways to begin stand on, in a right pane from `x`, `w` wide
/// and `h` high, under `lines` lines of words (ui/sheet.rs).
pub fn ways_card(m: Metrics, x: u32, w: u32, h: u32, lines: usize) -> (u32, u32, u32, u32) {
    let rows = 3 * m.px(WAY_H) + 2 * m.px(WAY_GAP);
    card_at(m, x, w, h, lines as u32 * m.px(WAYS_WORDS_H) + m.px(WAYS_WORDS_GAP) + rows)
}

/// Where the words above the ways to begin stand: the top of the card's
/// inside.
pub fn ways_words_at(m: Metrics, x: u32, w: u32, h: u32, lines: usize) -> (u32, u32) {
    let (left, top, _) = card_inside(m, ways_card(m, x, w, h, lines));
    (left, top)
}

/// Where each way to begin is drawn in a right pane from `x`, `w` wide
/// and `h` high: one row each under the words, in the order of WAYS.
pub fn ways_at(m: Metrics, x: u32, w: u32, h: u32, lines: usize) -> [(u32, u32, u32, u32); 3] {
    let (left, words, width) = card_inside(m, ways_card(m, x, w, h, lines));
    let width = width.min(m.px(WAY_MAX_W));
    let top = words + lines as u32 * m.px(WAYS_WORDS_H) + m.px(WAYS_WORDS_GAP);
    let at = |n: u32| (left, top + n * (m.px(WAY_H) + m.px(WAY_GAP)), width, m.px(WAY_H));
    [at(0), at(1), at(2)]
}

/// The key chip of a way to begin: its width for `keys`, and its height.
pub fn way_chip(m: Metrics, keys: &str) -> (u32, u32) {
    let keys_w = measure_ttf(keys, small_px()).max(0) as u32;
    (keys_w + 2 * m.px(8), m.px(SMALL_LINE) + m.px(8))
}

/// How wide the words of a way to begin may run in a row `w` wide: left
/// of its key chip, past its mark.
pub fn way_room(m: Metrics, w: u32, keys: &str) -> u32 {
    w.saturating_sub(way_chip(m, keys).0 + 4 * m.px(PAD))
}

/// What a press of the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// A chat in the list, by its place in the chats.
    Chat(usize),
    Compose,
    /// The search hint, one of the keys under the list or a way to begin:
    /// what its key does.
    Key(Key),
}

fn inside(x: u32, y: u32, (rx, ry, rw, rh): (u32, u32, u32, u32)) -> bool {
    (rx..rx + rw).contains(&x) && (ry..ry + rh).contains(&y)
}

/// The key under the list at `x`, `y`, if any.
fn key_at(m: Metrics, f: &Foot, x: u32, y: u32) -> Option<Key> {
    let line = f.lines.get((y.checked_sub(f.y)? / f.line_h.max(1)) as usize)?;
    let width = |s: &str| measure_ttf(s, small_px()).max(0) as u32;
    let mut left = m.px(PAD);
    for word in line.split(KEY_GAP) {
        let right = left + width(word);
        if (left..right).contains(&x) {
            return KEYS.iter().position(|k| *k == word).map(|n| ACTIONS[n]);
        }
        left = right + width(KEY_GAP);
    }
    None
}

/// What each of KEYS does, in its order.
const ACTIONS: [Key; 4] = [Key::Invite, Key::Address, Key::Connect, Key::Accept];

/// What a press at `x`, `y` of a window `w` by `h` is on.
pub fn press(
    model: &Model,
    screen: Screen,
    m: Metrics,
    (w, h): (u32, u32),
    x: i32,
    y: i32,
) -> Option<Press> {
    let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
    let list_w = m.list_w(w);
    if x < list_w {
        if y < m.px(HEADER_H) {
            return Some(Press::Key(Key::Search));
        }
        let f = foot(m, list_w, h);
        if y >= f.band {
            return key_at(m, &f, x, y).map(Press::Key);
        }
        let row_h = m.px(ROW_H);
        let row =
            rows(model, m, list_w, h).into_iter().find(|&(_, top)| (top..top + row_h).contains(&y));
        return row.map(|(i, _)| Press::Chat(i));
    }
    let chat = pane(model, screen) == Pane::Chat;
    let (right_x, right_w) = (list_w + 1, w.saturating_sub(list_w + 1));
    if chat && model.begins() {
        let way = ways_at(
            m,
            right_x,
            right_w,
            h,
            ways_words(m, right_w, crate::model::says::nothing_open(model)).len(),
        )
        .iter()
        .position(|&r| inside(x, y, r));
        return way.map(|n| Press::Key(WAYS[n].key));
    }
    let at = compose_at(m, right_x, right_w, h);
    (chat && inside(x, y, at)).then_some(Press::Compose)
}
