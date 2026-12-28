use nonos_keymap::POLICY_LAYOUTS;
use nonos_policy_proto::keyboard_layout_labels::KEYBOARD_LAYOUT_LABELS;

use nonos_policy_proto::Field;

use crate::clients::policy;
use crate::render;
use crate::render::chrome::Key;
use crate::render::ink::Style;
use crate::render::theme::HINT;
use crate::render::widgets::lines;
use crate::render::widgets::rows::{self, Row};
use crate::server::step::{default_key, list_nav, Outcome};
use crate::state::Context;

/*
 * Only the layouts the PS/2 and USB keyboard drivers have tables for. The
 * policy lists more, and offering one of those would change a setting that
 * no key press ever reads.
 */
/// The first screen has nothing before it.
const FIRST: &[Key] = &[("\u{2191}\u{2193}", "Choose"), ("Enter", "Next")];

const COUNT: usize = POLICY_LAYOUTS.len();

/// The policy's index for the chosen row.
pub fn layout(sel: u8) -> u8 {
    POLICY_LAYOUTS.get(sel as usize).copied().unwrap_or(POLICY_LAYOUTS[0])
}

pub fn label(sel: u8) -> &'static [u8] {
    KEYBOARD_LAYOUT_LABELS.get(layout(sel) as usize).copied().unwrap_or(b"?")
}

pub fn draw(ctx: &Context) {
    render::frame(ctx, b"Keyboard", b"Which layout do your keys follow?", FIRST);
    let mut items = [Row::default(); COUNT];
    for (i, item) in items.iter_mut().enumerate() {
        item.name = label(i as u8);
    }
    let cv = &mut render::canvas(ctx);
    let l = render::layout_of(ctx);
    let y = rows::list(cv, &items, ctx.kbd_sel as usize);
    let any = b"Ctrl+Alt+Space changes the layout at any time.";
    /* With no key come and the disk late, the keys hint gives its room to
     * the two notices, which then fit the smallest display. */
    let mut y = y;
    if !(ctx.store_late && ctx.keyless.offered) {
        y = lines::say(cv, y + l.gap, any, Style::Hint, HINT);
    }
    if ctx.store_late {
        y = super::late::notice(ctx, cv, y);
    }
    if ctx.keyless.offered {
        super::keyless::notice(ctx, cv, y);
    }
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    if let Some(o) = list_nav(&mut ctx.kbd_sel, COUNT as u8, code) {
        return o;
    }
    let o = default_key(code);
    let advancing = matches!(o, Outcome::Advance);
    let written = super::keyboard_live::write_on_advance(
        advancing,
        ctx.policy_port,
        layout(ctx.kbd_sel),
        |port, value| policy::set_u8(port, Field::KeyboardLayout as u32, value),
    );
    if let Some(line) = super::keyboard_live::unsaved_line(advancing, written) {
        crate::server::say::say(line.as_bytes());
    }
    o
}
