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

//! The prompt that chooses or changes the passphrase, on the first output,
//! over everything else the chrome draws.

use super::super::dialog_kit::{border, button, fill, ink, margin};
use super::super::dialog_text::{line, wrap_at};
use crate::render::ui_font::{line_h, px, TITLE_PX, UI_PX};
use crate::state::lock::choose::ChooseNote;
use crate::state::lock::geometry::prompt;
use crate::state::lock::{words, ChooseStep, Purpose};
use crate::state::Context;
use nonos_lock::rules::Refusal;

pub fn paint(ctx: &Context) {
    let Some(c) = ctx.lock.choose.as_ref() else { return };
    let out = ctx.lock.outputs.first().copied().unwrap_or((0, 0, ctx.width, ctx.height));
    let p = prompt(out, super::unit());
    let (panel, k) = (super::rect(p.panel), ink());
    fill(ctx, panel, k.panel);
    border(ctx, panel, k.border);
    let (x, max_w) = (panel.x + margin(), panel.w.saturating_sub(margin() * 2));
    let mut y = panel.y + margin();
    let title = match c.purpose() {
        Purpose::First => words::CHOOSE_FIRST,
        Purpose::Change => words::CHOOSE_CHANGE,
    };
    line(ctx, x, y, title, k.fg, TITLE_PX, max_w);
    y += line_h(TITLE_PX) + line_h(UI_PX) / 3;
    let mut rest = words::CANNOT_RECOVER;
    let label_y = p.field.1.saturating_sub(line_h(UI_PX) + px(6));
    while !rest.is_empty() && y + line_h(UI_PX) <= label_y {
        let end = wrap_at(rest, UI_PX, max_w);
        line(ctx, x, y, &rest[..end], k.dim, UI_PX, max_w);
        rest = rest[end..].trim_start();
        y += line_h(UI_PX);
    }
    let (label, chars) = match c.step() {
        ChooseStep::Current => (words::ASK_CURRENT, c.current.chars()),
        ChooseStep::New => (words::ASK_NEW, c.new.chars()),
        ChooseStep::Again | ChooseStep::Saving => (words::ASK_AGAIN, c.again.chars()),
        ChooseStep::GiveUp => (words::ASK_GIVE_UP, c.again.chars()),
    };
    line(ctx, x, label_y, label, k.fg, UI_PX, max_w);
    let saving = c.step() == ChooseStep::Saving;
    let (primary, secondary) = buttons(c.step(), c.purpose());
    // What Enter and Esc do, for the keyboard alone: the buttons' own words.
    let keys = alloc::format!("{} {primary}, {} {secondary}", words::ENTER_FOR, words::ESC_FOR);
    let hint = if saving { "" } else { keys.as_str() };
    super::field::paint(ctx, p.field, chars, hint, !saving);
    if let Some(note) = note(c.note()) {
        let ny = p.field.1 + p.field.3 + px(6);
        line(ctx, x, ny, note, k.warn, UI_PX, max_w);
    }
    button(ctx, super::rect(p.primary), k.act, primary, true);
    button(ctx, super::rect(p.secondary), k.quiet, secondary, false);
}

/// The words of the step's button, which Enter presses, and of the one
/// that closes the prompt, which Esc presses.
pub fn buttons(step: ChooseStep, purpose: Purpose) -> (&'static str, &'static str) {
    let primary = match step {
        ChooseStep::Current | ChooseStep::New => words::NEXT,
        ChooseStep::Again => words::SAVE,
        ChooseStep::Saving => words::SAVING,
        ChooseStep::GiveUp => words::GIVE_UP,
    };
    let secondary = match purpose {
        Purpose::First => words::NOT_NOW,
        Purpose::Change => words::CANCEL,
    };
    (primary, secondary)
}

fn note(n: ChooseNote) -> Option<&'static str> {
    Some(match n {
        ChooseNote::None => return None,
        ChooseNote::Refused(Refusal::Short) => words::TOO_SHORT,
        ChooseNote::Refused(Refusal::Long) => words::TOO_LONG,
        ChooseNote::Refused(Refusal::NotText) => words::NOT_TEXT,
        ChooseNote::Refused(Refusal::Mismatch) => words::MISMATCH,
        ChooseNote::Wrong => words::NOT_CURRENT,
        ChooseNote::Wait => words::WAIT_THEN,
        ChooseNote::Failed => words::NOT_SAVED,
        ChooseNote::Stuck => words::STUCK,
    })
}
