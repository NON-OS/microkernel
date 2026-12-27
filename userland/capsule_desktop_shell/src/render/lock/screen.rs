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

//! The lock screen on every output: the time, the date, the field, what
//! the last attempt came to, and the battery.

use alloc::format;
use alloc::string::String;

use nonos_libc::mk_uptime_ms;

use super::super::dialog_kit::{border, button, fill, ink};
use super::super::dialog_text::line;
use crate::render::layout::Rect;
use crate::render::measure_aa::measure_aa;
use crate::render::text_aa::text_aa;
use crate::render::ui_font::{line_h, TITLE_PX, UI_PX};
use crate::state::indicators::battery_text::SPOKEN_MAX;
use crate::state::indicators::clock_stamp::{stamp, STAMP_LEN};
use crate::state::lock::geometry::{card, places};
use crate::state::lock::unread::{buttons, Act};
use crate::state::lock::veil::ground;
use crate::state::lock::{caps_note, words, Note, Phase};
use crate::state::Context;
use nonos_toolkit::theme::roles;

use super::unit::{unit, TIME_PX};

/// Paint the lock screen when it is up; true when it was.
pub fn paint(ctx: &Context) -> bool {
    if !ctx.lock.screen.covers() {
        return false;
    }
    let curtain = ground(roles().bg.argb(), ctx.lock.lets_through());
    fill(ctx, Rect { x: 0, y: 0, w: ctx.width, h: ctx.height }, curtain);
    let mut buf = [0u8; STAMP_LEN];
    let n = stamp(&mut buf, ctx.readings.clock_24h, ctx.readings.tz_hours).unwrap_or(0);
    let when = core::str::from_utf8(&buf[..n]).unwrap_or("");
    // "Mon 02 Nov  07:42" and " 7:42 PM": the date first, then the time.
    let (date, time) = (when.get(..10).unwrap_or(""), when.get(12..).unwrap_or("").trim());
    let note = note_text(ctx);
    let whole = (0, 0, ctx.width, ctx.height);
    let outputs: &[(u32, u32, u32, u32)] =
        if ctx.lock.outputs.is_empty() { core::slice::from_ref(&whole) } else { &ctx.lock.outputs };
    for &o in outputs {
        one(ctx, o, (date, time), &note);
    }
    true
}

fn one(ctx: &Context, o: (u32, u32, u32, u32), (date, time): (&str, &str), note: &(String, u32)) {
    let p = places(o, unit());
    let centre = |text: &str, size: f32| o.0 + o.2.saturating_sub(measure_aa(text, size)) / 2;
    let mut buf = [0u8; SPOKEN_MAX];
    let battery = super::battery::words(&mut buf);
    let (label, k) = (if time.is_empty() { words::LOCKED } else { time }, roles());
    if ctx.lock.lets_through() {
        // Their colours are for the ground, so over a picture they keep it.
        let last = battery.map_or(0, |_| super::battery::top(0, UI_PX));
        let r = super::rect(card(o, unit(), last + line_h(UI_PX)));
        fill(ctx, r, k.bg.argb());
        border(ctx, r, k.border.argb());
    }
    text_aa(ctx, centre(label, TIME_PX), p.time_y, label, k.text.argb(), TIME_PX);
    if !date.is_empty() {
        text_aa(ctx, centre(date, TITLE_PX), p.date_y, date, k.muted.argb(), TITLE_PX);
    }
    let live = ctx.lock.screen.phase() == Phase::Locked;
    let chars = ctx.lock.screen.field.chars();
    // The field is as wide at every text size, for its dots; when the hint
    // that says to press Enter no longer fits in it, it is said whole on the
    // line under the field instead, while nothing else is said there.
    let inside = super::field::holds(p.field, words::FIELD_HINT);
    let hint = if inside { words::FIELD_HINT } else { "" };
    if unread(ctx) {
        // Where the field was: the record cannot be read, and the person
        // can ask again or power off.
        let [again, off] = buttons(p.field);
        let ring = ctx.lock.unread.focused();
        button(ctx, super::rect(again), ink().act, words::TRY_AGAIN, ring == Act::TryAgain);
        button(ctx, super::rect(off), ink().quiet, words::POWER_OFF, ring == Act::PowerOff);
    } else {
        super::field::paint(ctx, p.field, chars, hint, live);
    }
    let (text, colour) = match (note.0.as_str(), chars) {
        ("", 0) if !inside => (words::FIELD_HINT, k.muted.argb()),
        (text, _) => (text, note.1),
    };
    if !text.is_empty() {
        line(ctx, centre(text, UI_PX), p.note_y, text, colour, UI_PX, o.2);
    }
    if let Some((text, colour)) = battery {
        let y = super::battery::top(p.note_y, UI_PX);
        line(ctx, centre(text, UI_PX), y, text, colour, UI_PX, o.2);
    }
}

/// Whether the record has been waited for past the deadline.
fn unread(ctx: &Context) -> bool {
    ctx.lock.verifier.waiting() && ctx.lock.unread.past(mk_uptime_ms())
}

/// What to say under the field, and in what colour.
fn note_text(ctx: &Context) -> (String, u32) {
    let (s, k) = (&ctx.lock.screen, roles());
    let (dim, warn) = (k.muted.argb(), k.warn.argb());
    if s.phase() == Phase::Checking {
        return (String::from(words::CHECKING), dim);
    }
    if unread(ctx) {
        return (String::from(words::UNREADABLE), warn);
    }
    if ctx.lock.verifier.waiting() {
        return (String::from(words::NOT_READY), warn);
    }
    let wait = s.wait_left(mk_uptime_ms());
    let wrong = match s.note() {
        Note::Wrong { failures } if failures > 1 => format!("{failures} {}", words::WRONG_MANY),
        Note::Wrong { .. } => String::from(words::WRONG_ONE),
        Note::Unavailable => return (String::from(words::NO_ANSWER), warn),
        Note::None => String::new(),
    };
    if wait > 0 {
        let secs = wait.div_ceil(1000);
        let w = format!("{} {secs} {}", words::WAIT_BEFORE, words::SECONDS);
        return (if wrong.is_empty() { w } else { format!("{wrong}. {w}") }, warn);
    }
    match caps_note(ctx.lock.caps, &wrong) {
        Some(caps) => (String::from(caps), warn),
        None => (wrong, warn),
    }
}
