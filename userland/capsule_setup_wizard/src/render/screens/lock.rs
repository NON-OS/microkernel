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
 * The passphrase of the lock screen: typed, then typed again, shown as dots.
 * Not asked when installing: the installed system asks on its first start.
 */

use nonos_lock::rules::Refusal;

use crate::lock::{Keyed, Stage};
use crate::render;
use crate::render::chrome::Key;
use crate::render::ink::Style;
use crate::render::theme::{HINT, REFUSED};
use crate::render::widgets::{field, lines};
use crate::server::step::{Outcome, K_ENTER, K_ENTER_LF};
use crate::state::Context;

const RULES: &[&[u8]] = &[
    b"At least 8 characters. N\xD8NOS keeps a slow hash of it, never the passphrase.",
    b"Asked at every start, after the idle time in Settings, on Super+L and on closing the lid.",
    b"A forgotten passphrase cannot be recovered.",
];

const TYPE: Key = ("A to Z", "Type");
const NEXT: Key = ("Enter", "Next");
const BACK: Key = ("Esc", "Back");

pub fn draw(ctx: &Context) {
    let (sub, keys): (&[u8], &[Key]) = match ctx.lock.stage {
        Stage::New if ctx.navigation.can_defer_lock() && ctx.lock.new.is_empty() => (
            b"Type a passphrase. To install to a disk, press Enter and choose Install first.",
            &[TYPE, ("Enter", "Install first"), BACK],
        ),
        Stage::New => (b"Type a passphrase for the lock screen.", &[TYPE, NEXT, BACK]),
        Stage::Again => (b"Type the same passphrase again.", &[TYPE, NEXT, ("Esc", "Start over")]),
        Stage::Chosen => (
            b"Chosen. It is saved when setup finishes.",
            &[("Backspace", "Choose another"), NEXT, BACK],
        ),
    };
    render::frame(ctx, b"Lock screen", sub, keys);
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let typed = match ctx.lock.stage {
        Stage::New => ctx.lock.new.chars(),
        Stage::Again => ctx.lock.again.chars(),
        Stage::Chosen => 0,
    };
    let empty = if ctx.lock.stage == Stage::Chosen { "Passphrase chosen" } else { "Passphrase" };
    let y = field::hidden(cv, l.body_y, typed, empty) + l.gap;
    let said: &[u8] = match ctx.lock.refused {
        Some(Refusal::Short) => b"At least 8 characters, and not only spaces.",
        Some(Refusal::Long) => b"At most 256 bytes.",
        Some(Refusal::NotText) => b"Use letters, digits, spaces and punctuation.",
        Some(Refusal::Mismatch) => b"The two entries differ. Type the passphrase again.",
        None => b"",
    };
    let y = if said.is_empty() { y } else { lines::say(cv, y, said, Style::Body, REFUSED) + l.pad };
    lines::hints(cv, y, RULES, HINT);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    if matches!(code, K_ENTER | K_ENTER_LF)
        && ctx.lock.stage == Stage::New
        && ctx.lock.new.is_empty()
        && ctx.navigation.can_defer_lock()
    {
        return Outcome::DeferLock;
    }
    let before = ctx.lock.stage;
    let keyed = ctx.lock.key(code);
    if let Some(line) = crate::lock::stage_line(before, ctx.lock.stage) {
        crate::server::say::say(line);
    }
    match keyed {
        Keyed::Advance => Outcome::Advance,
        Keyed::Back => Outcome::Back,
        Keyed::Stay => Outcome::Stay,
    }
}
