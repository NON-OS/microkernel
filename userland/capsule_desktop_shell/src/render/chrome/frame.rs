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

//! The shell's whole paint: the desk surface under the windows, then the
//! chrome over them, each drawn whole on its hidden backing, or on one
//! backing off screen and copied over it, the painters pointed at each frame
//! in turn (render/whole_frame.rs). A frame that changed a band of rows only
//! is drawn, compared and copied in that band (render/band_frame.rs).

use crate::render::back_refused::Note;
use crate::render::band_frame::{band_of, draw_band, Pair, Rows, NONE};
use crate::render::changed_rows::rows_apart;
use crate::state::ctx::flip::Flip;
use crate::state::Context;
use nonos_app_skeleton::log_line::Line;
use nonos_libc::slice::debug_held::debug_line_if_held;

use super::sent::Painted;
use super::show::Changed;

pub fn paint_chrome(ctx: &mut Context) -> Painted {
    paint_chrome_in(ctx, Changed::Whole)
}

/// The same, for a frame that changed only `changed` of the screen: the
/// whole frame is drawn, and only that part is composed again (show.rs).
/// A surface whose part frame came out the same as the one on screen is
/// not shown again (render/whole_frame.rs). What became of each surface's
/// frame, and so whether the caller owes a damage commit (sent.rs).
pub fn paint_chrome_in(ctx: &mut Context, changed: Changed) -> Painted {
    paint_chrome_parts(ctx, changed, &[])
}

/// The same, for a frame that changed `changed` and `parts` besides: a part
/// frame is drawn as the band of rows they all span when each surface flips
/// or the off-screen frame is there to draw it on, and whole when not.
pub fn paint_chrome_parts(
    ctx: &mut Context,
    changed: Changed,
    parts: &[(u32, u32, u32, u32)],
) -> Painted {
    let frame_start = crate::frametime::begin();
    ctx.palette = super::super::palette::current();
    let row_words = (ctx.stride / 4) as usize;
    let words = row_words * ctx.height as usize;
    if let Some(rows) = band(ctx, changed, parts, words) {
        let painted = paint_band(ctx, changed, rows, (words, row_words));
        crate::frametime::end(frame_start);
        return painted;
    }
    let (desk, chrome) = (ctx.desk.next_va(), ctx.chrome.next_va());
    // A whole frame is held to the one on screen as a part frame is, so a
    // surface it did not change is not shown again (render/changed_rows.rs).
    let (desk_shown, chrome_shown) = (Some(ctx.desk.shown_va()), Some(ctx.chrome.shown_va()));
    // Every painter draws on `backing_va`; it points at the frame drawn for
    // each pass, and at the chrome again after them.
    // A surface the compositor does not read yet (setup, a reshape) is
    // drawn on in place: the first frame of the desktop made and zeroed a
    // frame on the heap the size of the screen for each surface, painted it
    // and copied it over, to keep a reader that was not there from seeing
    // it half drawn.
    let mut back = core::mem::take(&mut ctx.back);
    let mut refused = ctx.back_refused;
    let desk_new = match ctx.desk.unseen() {
        true => {
            ctx.backing_va = desk;
            paint_desk(ctx);
            true
        }
        false => super::super::whole_frame::draw_whole(
            &mut back,
            &mut refused,
            desk,
            desk_shown,
            words,
            row_words,
            |va| {
                ctx.backing_va = va;
                paint_desk(ctx);
            },
        ),
    };
    let chrome_new = match ctx.chrome.unseen() {
        true => {
            ctx.backing_va = chrome;
            super::paint_over_windows(ctx);
            true
        }
        false => super::super::whole_frame::draw_whole(
            &mut back,
            &mut refused,
            chrome,
            chrome_shown,
            words,
            row_words,
            |va| {
                ctx.backing_va = va;
                super::paint_over_windows(ctx);
            },
        ),
    };
    ctx.back = back;
    say(refused.take_note());
    ctx.back_refused = refused;
    let rows = |new: bool, f: Flip| {
        let on_two = new && f.flips();
        on_two.then(|| rows_apart(f.next_va(), f.shown_va(), words, row_words)).flatten()
    };
    let spans = (rows(desk_new, ctx.desk), rows(chrome_new, ctx.chrome));
    let flips = (ctx.desk.flips(), ctx.chrome.flips());
    let painted = super::show::show(ctx, changed, (desk_new, chrome_new), spans);
    let (desk_taken, chrome_taken) = (painted.desk.taken(), painted.chrome.taken());
    ctx.apart.desk = after_whole(ctx.apart.desk, (desk_new, flips.0, desk_taken), spans.0);
    ctx.apart.chrome = after_whole(ctx.apart.chrome, (chrome_new, flips.1, chrome_taken), spans.1);
    ctx.backing_va = ctx.chrome.shown_va();
    crate::frametime::end(frame_start);
    painted
}

/// The band a frame is drawn as: the rows its parts span, for a part frame
/// whose every surface either flips, and is drawn on its hidden backing, or
/// has the off-screen frame there to draw on; None to draw it whole.
pub fn band(
    ctx: &Context,
    changed: Changed,
    parts: &[(u32, u32, u32, u32)],
    words: usize,
) -> Option<Rows> {
    let Changed::Part(x, y, w, h) = changed else { return None };
    let kept = ctx.back.len() == words;
    if !(kept || ctx.desk.flips() && ctx.chrome.flips()) {
        return None;
    }
    let mut all = alloc::vec::Vec::with_capacity(parts.len() + 1);
    all.push((x, y, w, h));
    all.extend_from_slice(parts);
    band_of(&all, ctx.height)
}

/// A band frame: both surfaces drawn in `rows` alone, on the hidden backing
/// or the off-screen frame (render/band_frame.rs).
fn paint_band(
    ctx: &mut Context,
    changed: Changed,
    rows: Rows,
    (words, row_words): (usize, usize),
) -> Painted {
    let (desk, chrome) =
        ((ctx.desk.next_va(), ctx.desk.shown_va()), (ctx.chrome.next_va(), ctx.chrome.shown_va()));
    let pairs = ctx.apart;
    let mut back = core::mem::take(&mut ctx.back);
    ctx.band = Some(rows);
    let (desk_new, desk_apart) =
        draw_band(&mut back, desk, (words, row_words), (rows, pairs.desk), |va| {
            ctx.backing_va = va;
            paint_desk(ctx);
        });
    let (chrome_new, chrome_apart) =
        draw_band(&mut back, chrome, (words, row_words), (rows, pairs.chrome), |va| {
            ctx.backing_va = va;
            super::paint_over_windows(ctx);
        });
    ctx.band = None;
    ctx.back = back;
    let flips = (ctx.desk.flips(), ctx.chrome.flips());
    let spans = (desk_new.then_some(rows), chrome_new.then_some(rows));
    let painted = super::show::show(ctx, changed, (desk_new, chrome_new), spans);
    let (desk_taken, chrome_taken) = (painted.desk.taken(), painted.chrome.taken());
    ctx.apart.desk = after_band((desk_new, flips.0, desk_taken), desk_apart);
    ctx.apart.chrome = after_band((chrome_new, flips.1, chrome_taken), chrome_apart);
    ctx.backing_va = ctx.chrome.shown_va();
    painted
}

/// What a surface's two backings hold after a whole frame that was `new`
/// on a surface that `flips`, `taken` by the compositor or not, `changed`
/// the rows it changed from the one on screen: those apart, the hidden
/// backing newest until taken. A frame the same as the screen left the
/// hidden backing as it was, and the screen is the newest. One backing
/// alone is every row apart, for when it becomes two.
fn after_whole(
    was: Pair,
    (new, flips, taken): (bool, bool, bool),
    changed: Option<(u32, u32)>,
) -> Pair {
    match (flips, new) {
        (false, _) => Pair::new(),
        (true, true) => Pair { apart: changed.unwrap_or(NONE), hidden_newest: !taken },
        (true, false) => Pair { apart: was.apart, hidden_newest: false },
    }
}

/// The same after a band frame, `apart` the rows its backings differ in.
fn after_band((new, flips, taken): (bool, bool, bool), apart: Rows) -> Pair {
    match (flips, new) {
        (false, _) => Pair::new(),
        (true, true) => Pair { apart, hidden_newest: !taken },
        (true, false) => Pair { apart: NONE, hidden_newest: false },
    }
}

/// The desktop's icons go on the desk surface, under every window, and on a
/// bare desk the line where to begin.
fn paint_desk(ctx: &mut Context) {
    super::clear_overlay::clear_overlay(ctx);
    super::super::desktop_icons::paint_desktop_icons(ctx);
    super::super::desktop_icons::paint_begin(ctx);
}

/// One line when the heap refused the back frame, or gave it again.
fn say(note: Note) {
    let line = Line::new(b"SHELL");
    let line = match note {
        Note::Nothing => return,
        Note::Refused(words) => line
            .text(b"no room for a back frame of ")
            .num(i64::try_from(words / 256).unwrap_or(i64::MAX))
            .text(b" KiB: the desktop is drawn straight on the screen and may flicker"),
        Note::Given => line.text(b"a back frame again: the desktop is drawn off screen"),
    };
    let _ = debug_line_if_held(line.bytes());
}
