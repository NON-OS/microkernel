/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

/*
 * The Apps step: which optional apps this machine runs. Each is on until
 * the person turns it off; what the system cannot run without is listed as
 * required and has no switch.
 */

use crate::render::chrome::Key;
use crate::render::ink::Style;
use alloc::vec::Vec;

use nonos_policy_proto::apps::REQUIRED;

use crate::render;
use crate::render::theme::{FG, HINT};
use crate::render::widgets::lines;
use crate::render::widgets::rows::{self, Row};
use crate::server::step::{default_key, list_nav, Outcome};
use crate::state::Context;

const K_SPACE: u32 = 0x20;

const OFF_MEANS: &[&[u8]] = &[
    b"An app turned off is not started and does not open. Turning off Linux and Qwen also stops every Linux package.",
];

const KEYS: &[Key] =
    &[("\u{2191}\u{2193}", "Choose"), ("Space", "On or off"), ("Enter", "Next"), ("Esc", "Back")];

pub fn draw(ctx: &Context) {
    render::frame(ctx, b"Apps", b"Which apps does this computer start?", KEYS);
    let l = render::layout_of(ctx);
    let cv = &mut render::canvas(ctx);
    let mut items = [Row::default(); 8];
    let mut n = 0;
    for (app, item) in crate::apps::listed(ctx.apps_present).zip(items.iter_mut()) {
        let value: &[u8] = if ctx.apps_off & app.bit != 0 { b"Off" } else { b"On" };
        *item = Row { name: app.name, about: app.purpose, value, help: b"", shut: false };
        n += 1;
    }
    let y = if n == 0 {
        lines::say(cv, l.body_y, b"No app in this image can be turned off.", Style::Body, FG)
    } else {
        rows::list(cv, &items[..n], ctx.apps_sel as usize)
    };
    let mut always = Vec::from(&b"Always on. "[..]);
    for what in REQUIRED {
        always.extend_from_slice(what);
        always.extend_from_slice(b". ");
    }
    let y = lines::say(cv, y + l.gap, always.trim_ascii_end(), Style::Hint, HINT);
    lines::hints(cv, y, OFF_MEANS, HINT);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    let listed = crate::apps::listed(ctx.apps_present).count() as u8;
    if let Some(o) = list_nav(&mut ctx.apps_sel, listed, code) {
        return o;
    }
    if code != K_SPACE {
        return default_key(code);
    }
    if let Some(app) = crate::apps::listed(ctx.apps_present).nth(ctx.apps_sel as usize) {
        ctx.apps_off ^= app.bit;
    }
    Outcome::Stay
}
