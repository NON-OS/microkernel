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

/*
 * What screen 1 says once no key has come, and the keyboard on screen the
 * screens that take typing show then (keyless/).
 */

use nonos_brand::screen::spots::Press;

use crate::keyless::caps;
use crate::render;
use crate::render::canvas::Canvas;
use crate::render::ink::{put, surface, width, Style};
use crate::render::theme::{BACKDROP, BAR, FG, HINT, ON_BAR, REFUSED, RULE};
use crate::render::widgets::{field, lines};
use crate::state::Context;

const SAID: &[u8] = b"No key has come from any keyboard.";
const WAY: &[u8] = b"The pointer can finish setup: click a layout, then Next. A keyboard on \
screen is shown where a name or a passphrase is typed.";

/* Under the layouts, from `y`: no key came, what was found, and the way on. */
pub fn notice(ctx: &Context, cv: &mut Canvas, y: u32) -> u32 {
    let l = render::layout_of(ctx);
    let mut y = lines::say(cv, y + l.gap, SAID, Style::Body, REFUSED) + l.pad;
    for line in ctx.keyless.found.lines() {
        y = lines::say(cv, y, line, Style::Body, FG);
    }
    lines::say(cv, y + l.pad, WAY, Style::Hint, HINT)
}

/*
 * The keyboard on screen, under the field of a screen that takes typing and
 * over its hints, down to the strip of keys.
 */
pub fn keyboard(ctx: &Context) {
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let x = l.col_x.saturating_sub(l.reach);
    let w = l.col_w + 2 * l.reach;
    let top = l.body_y + field::height(&l) + l.gap;
    let bottom = l.keys_y.saturating_sub(l.gap);
    let h = bottom.saturating_sub(top).min(w / 13 * 5);
    let y = bottom - h;
    cv.fill(x, y.saturating_sub(l.pad), w, h + l.pad, BACKDROP);
    for cap in caps(x, y, w, h, ctx.keyless.shift) {
        let on = cap.code == crate::keyless::SHIFT && ctx.keyless.shift;
        let (fill, ink) = if on { (BAR, ON_BAR) } else { (RULE, FG) };
        let r = cap.h / 6;
        surface(cv).fill_round(cap.x, cap.y, cap.w, cap.h, r, fill);
        let label = core::str::from_utf8(cap.label).unwrap_or("?");
        let tw = width(&l, label, Style::Body);
        let tx = cap.x + cap.w.saturating_sub(tw) / 2;
        let ty = cap.y + cap.h.saturating_sub(Style::Body.step(&l)) / 2;
        put(cv, tx, ty, label, Style::Body, ink);
        cv.spot((cap.x, cap.y, cap.w, cap.h), Press::Key(cap.code));
    }
}
