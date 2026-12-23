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
 * The name step on screen: the name as typed, the rules, and why the last
 * refused key was refused.
 */

use crate::name::check;
use crate::render;
use crate::render::chrome::Key;
use crate::render::ink::Style;
use crate::render::theme::{HINT, REFUSED};
use crate::render::widgets::{field, lines, text::cat};
use crate::server::step::Outcome;
use crate::state::Context;
use crate::text::{key, Typed};

const RULES: &[&[u8]] = &[
    b"1 to 32 lowercase letters, digits, - and _, starting with a letter.",
    b"Leave it empty to be called nonos.",
    b"Install keeps your name; an amnesic session forgets it.",
];

const KEYS: &[Key] = &[("A to Z", "Type a name"), ("Enter", "Next"), ("Esc", "Back")];

pub fn draw(ctx: &Context) {
    render::frame(ctx, b"Your name", b"The Terminal shows it as name@host.", KEYS);
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let n = &ctx.name;
    let y = field::draw(cv, l.body_y, n.typed(), "nonos") + l.gap;
    let y = match n.refused {
        Some((byte, why)) => {
            let mut line = [0u8; 64];
            let said = cat(&mut line, &[b"Refused \"", &[byte], b"\": ", why.text()]);
            lines::say(cv, y, said, Style::Body, REFUSED) + l.pad
        }
        None => y,
    };
    lines::hints(cv, y, RULES, HINT);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    let n = &mut ctx.name;
    // Why a key was refused is said until the next one, whatever it does.
    let before = n.refused.take();
    match key(&mut n.line, &mut n.len, code, check) {
        Typed::Changed => {}
        Typed::Refused(why) => n.refused = Some((code as u8, why)),
        Typed::Enter => return Outcome::Advance,
        Typed::Esc => return Outcome::Back,
        Typed::Ignored => n.refused = before,
    }
    Outcome::Stay
}
