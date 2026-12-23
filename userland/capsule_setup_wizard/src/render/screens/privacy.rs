use crate::render::chrome;
use crate::render::ink::Style;
use crate::render::theme::{FG, HINT};
use crate::render::{self, widgets::lines};
use crate::server::step::{default_key, Outcome};
use crate::state::Context;

/*
 * Nothing here is a switch, because nothing reads one: each line says what
 * the code does on every boot, whatever setup is told.
 */
const FACTS: [(&[u8], &[u8]); 3] = [
    (
        b"A random hardware (MAC) address at every start",
        b"No network sees the address the card was made with. On Hyper-V the host may set the address instead.",
    ),
    (
        b"Memory is wiped at shutdown and restart",
        b"Both wipe process memory, kernel stacks and held keys first.",
    ),
    (b"No telemetry", b"N\xD8NOS sends none, so there is no switch for it."),
];

pub fn draw(ctx: &Context) {
    render::frame(ctx, b"Privacy", b"What N\xD8NOS does without being asked", chrome::PLAIN);
    let cv = &mut render::canvas(ctx);
    let l = render::layout_of(ctx);
    let mut y = l.body_y;
    for (what, how) in FACTS {
        y = lines::say(cv, y, what, Style::Strong, FG);
        y = lines::say(cv, y, how, Style::Hint, HINT) + l.gap + l.pad;
    }
}

pub fn on_key(_ctx: &mut Context, code: u32) -> Outcome {
    default_key(code)
}
