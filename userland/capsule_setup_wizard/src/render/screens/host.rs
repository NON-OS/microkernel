/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

/*
 * The computer-name step on screen: the name as typed, the rules, and why
 * the last key or Enter was refused.
 */

use crate::host::{check, Refused};
use crate::render;
use crate::render::chrome::Key;
use crate::render::ink::Style;
use crate::render::theme::{HINT, REFUSED};
use crate::render::widgets::{field, lines, text::cat};
use crate::server::step::Outcome;
use crate::state::Context;
use crate::text::{key, Typed};

const RULES: &[&[u8]] = &[
    b"Up to 63 lowercase letters, digits and -. Starts with a letter, never ends in -.",
    b"Leave it empty to call this computer nonos.",
    b"Install keeps the name; an amnesic session forgets it.",
];

const KEYS: &[Key] = &[("A to Z", "Type a name"), ("Enter", "Next"), ("Esc", "Back")];

pub fn draw(ctx: &Context) {
    render::frame(ctx, b"Computer name", b"The host in name@host.", KEYS);
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let y = field::draw(cv, l.body_y, ctx.host.typed(), "nonos") + l.gap;
    let mut line = [0u8; 80];
    let y = match ctx.host.refused {
        None => y,
        Some((byte, why)) => {
            let said = match why {
                Refused::DashLast => cat(&mut line, &[b"Not yet: ", why.text()]),
                _ => cat(&mut line, &[b"Refused \"", &[byte], b"\": ", why.text()]),
            };
            lines::say(cv, y, said, Style::Body, REFUSED) + l.pad
        }
    };
    lines::hints(cv, y, RULES, HINT);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    let n = &mut ctx.host;
    // Why a key was refused is said until the next one, whatever it does.
    let before = n.refused.take();
    match key(&mut n.line, &mut n.len, code, check) {
        Typed::Changed => {}
        Typed::Refused(why) => n.refused = Some((code as u8, why)),
        Typed::Enter if n.typed().last() == Some(&b'-') => {
            n.refused = Some((b'-', Refused::DashLast));
        }
        Typed::Enter => return Outcome::Advance,
        Typed::Esc => return Outcome::Back,
        Typed::Ignored => n.refused = before,
    }
    Outcome::Stay
}
