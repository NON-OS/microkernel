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
//! The selected listing: what it is, who stands behind it, and whether this
//! machine will run it.

use core::sync::atomic::{AtomicBool, Ordering};

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Rect};

use super::bytes::as_str;
use super::metrics::metrics;
use crate::store::state::State;

/// How far each part of the pane drops the next below it, in logical pixels:
/// the name, the publisher, a version or description line, and the air
/// before and after the description.
const TITLE_DROP: u32 = 32;
const PUBLISHER_DROP: u32 = 22;
const LINE: u32 = 20;
const BEFORE_DESCRIPTION: u32 = 6;
const AFTER_DESCRIPTION: u32 = 10;

/// Whether the last frame drew the selected listing's name whole: Install
/// asks for nothing a person was not shown by its whole name.
static NAMED: AtomicBool = AtomicBool::new(false);

pub fn named() -> bool {
    NAMED.load(Ordering::Relaxed)
}

pub fn paint(state: &State, fb: &mut PaintBuffer, x: u32, y: u32, w: u32, h: u32) {
    NAMED.store(false, Ordering::Relaxed);
    let (r, m, s) = (roles(), metrics(), scale());
    let drop = |logical: u32| s.px(logical) as i32;
    Card::new().draw(fb, Rect { x, y, w, h });
    let left = x + m.detail_pad;
    let room = w.saturating_sub(m.detail_pad * 2);
    let mut top = y as i32 + m.detail_pad as i32;
    let Some(listing) = state.current() else {
        text::left(fb, left, top, "Nothing selected", r.muted, m.body_px);
        return;
    };
    /* The name whole, on as many lines as it takes, a word too long for the
     * pane broken across them. */
    let name = as_str(&listing.name);
    let step = line_height(m.title_px).max(1);
    let lines = text::wrap_hard(name, room, m.title_px);
    for (i, &(a, b)) in lines.iter().enumerate() {
        text::left(fb, left, top + i as i32 * step, &name[a..b], r.text, m.title_px);
    }
    let below = top + lines.len().saturating_sub(1) as i32 * step + step;
    let inside = lines.iter().all(|&(a, b)| text::width(&name[a..b], m.title_px) <= room);
    NAMED.store(inside && below <= (y + h) as i32, Ordering::Relaxed);
    top += lines.len().saturating_sub(1) as i32 * step + drop(TITLE_DROP);

    if let Some(d) = &listing.known.detail {
        text::left(fb, left, top, as_str(&d.publisher), r.accent, m.small_px);
        top += drop(PUBLISHER_DROP);
        top = super::developer_key::paint(fb, listing, &d.publisher_key, (left, room), top);
        /*
         * Which version, before anything else. Where the bytes come from is
         * provenance the install checks, not a label.
         */
        if let Some(rel) = &listing.known.release {
            let mut line = b"Version ".to_vec();
            line.extend_from_slice(rel.short_version());
            text::left(fb, left, top, as_str(&line), r.muted, m.small_px);
            top += drop(LINE);
        }
        top = super::built_here::paint(fb, listing, (left, room), top);
        top = super::rebuilt::paint(fb, listing, (left, room), top);
        if let Some(p) = &listing.known.price {
            top = super::price_lines::paint(fb, p, left, room, top);
        }
        top = super::reviews::paint(fb, listing, (left, room), top);
        if let Some(draft) = state.draft.as_ref().filter(|d| d.listing == listing.id) {
            top = super::review_draft::paint(fb, draft, (left, room), top);
        }
        top += drop(BEFORE_DESCRIPTION);
        let description = as_str(&d.description);
        for (start, end) in text::wrap(description, room, m.small_px).into_iter().take(4) {
            text::left(fb, left, top, &description[start..end], r.text_2, m.small_px);
            top += drop(LINE);
        }
        top += drop(AFTER_DESCRIPTION);
    }

    top = super::proof_pane::paint(fb, state, left, room, top);
    let bottom = (y + h) as i32 - m.detail_pad as i32;
    top = super::standing::paint(fb, state, left, room, (top, bottom));
    super::detail_foot::paint(fb, listing, (left, room), (top, (y + h) as i32));
}
