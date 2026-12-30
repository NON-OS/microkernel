//! The review screen: every answer in its group, and what was not saved.

use alloc::format;
use alloc::string::String;

use super::super::review_lines::{local_line, lock_line, mode_line, net_line, route_line};
use super::super::{appearance, keyboard, mode, timezone};
use super::table::{Answer, Table};
use super::told;
use crate::render;
use crate::render::chrome::Key;
use crate::render::ink::latin1;
use crate::state::Context;

const KEYS: &[Key] = &[("1 to 9", "Edit"), ("Enter", "Finish"), ("Esc", "Back")];

pub fn draw(ctx: &Context) {
    let then: &[u8] = if mode::keeps(ctx) {
        b"Enter applies these answers and opens the installer."
    } else {
        b"Enter applies these answers and starts the desktop."
    };
    render::frame(ctx, b"Review", then, KEYS);
    let cv = &mut render::canvas(ctx);
    let mut tz = [0u8; 6];
    let tz_len = timezone::label(ctx.tz_off, &mut tz);
    let empty = if ctx.name.len == 0 { " (left empty)" } else { "" };
    let name = format!("{}{empty}", latin1(ctx.name.shown()));
    let joined = ctx.net.joined.as_ref().map_or(&b"None joined"[..], |n| n.ssid());
    let wall = format!("{}, {} kept", latin1(appearance::name(ctx)), appearance::count(ctx));
    let qwen = match ctx.qwen.chosen(mode::keeps(ctx)) {
        Some(tier) => latin1(crate::qwen::label(tier)),
        None => String::from("None for now"),
    };
    let mut apps = [0u8; 96];
    let apps = latin1(crate::apps::said(ctx, &mut apps));
    let (kind, means) = mode_line(ctx);
    let groups: [&[Answer]; 4] = [
        &[
            Answer::edit("1", "Keyboard", latin1(keyboard::label(ctx.kbd_sel))),
            Answer::edit("2", "Time zone", latin1(&tz[..tz_len])),
        ],
        &[
            Answer::edit("3", "Name", name),
            Answer::edit("4", "Computer", latin1(ctx.host.shown()))
                .means(lock_line(ctx).map(latin1).unwrap_or_default()),
        ],
        &[
            Answer::edit("5", "Mode", latin1(kind)).means(latin1(means)),
            Answer::edit("6", "Wi-Fi", latin1(joined)).means(latin1(net_line(ctx))),
            Answer::said("Route", latin1(route_line(ctx))),
        ],
        &[
            Answer::edit("7", "Wallpaper", wall),
            Answer::edit("8", "Qwen model", qwen),
            Answer::said("Apps", apps),
            Answer::edit("9", "Installed software", latin1(local_line(ctx))),
        ],
    ];
    let told = told::lines(ctx);
    let end = Table { close: !told.is_empty() }.draw(cv, &groups);
    told::draw(cv, end, &told);
}
