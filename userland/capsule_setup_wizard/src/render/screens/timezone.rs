use nonos_app_skeleton::{KEY_DOWN, KEY_UP};

use crate::render;
use crate::render::chrome::{self, Key};
use crate::render::ink::Style;
use crate::render::theme::HINT;
use crate::render::widgets::rows::{Row, Rows};
use crate::render::widgets::{lines, scroll};
use crate::server::step::{default_key, Outcome};
use crate::state::Context;

/// The range the policy store accepts.
const WEST: i8 = -12;
const EAST: i8 = 14;

/// "UTC", or "UTC+5" / "UTC-11", into `out`; returns the length.
pub fn label(off: i8, out: &mut [u8; 6]) -> usize {
    out[..3].copy_from_slice(b"UTC");
    if off == 0 {
        return 3;
    }
    out[3] = if off < 0 { b'-' } else { b'+' };
    let n = off.unsigned_abs();
    if n >= 10 {
        out[4] = b'0' + n / 10;
        out[5] = b'0' + n % 10;
        return 6;
    }
    out[4] = b'0' + n;
    5
}

/// Every whole hour from WEST to EAST.
const ZONES: usize = (EAST - WEST) as usize + 1;
const EDITING: &[Key] = &[("\u{2191}\u{2193}", "Choose"), ("Enter or Esc", "Review")];

pub fn draw(ctx: &Context) {
    let keys = if ctx.navigation.editing() { EDITING } else { chrome::LIST };
    render::frame(ctx, b"Time zone", b"How far is your clock from UTC?", keys);
    let mut text = [[0u8; 6]; ZONES];
    let mut items = [Row::default(); ZONES];
    for (i, (out, item)) in text.iter_mut().zip(items.iter_mut()).enumerate() {
        let n = label(WEST + i as i8, out);
        item.name = &out[..n];
    }
    let cv = &mut render::canvas(ctx);
    let l = render::layout_of(ctx);
    let after = l.gap + 2 * Style::Hint.step(&l);
    let room = (l.body_end - l.body_y).saturating_sub(after);
    let at = Rows { row_h: l.tight_h, ..Rows::column(&l) };
    let shown = scroll::draw(cv, &at, &items, (ctx.tz_off - WEST) as usize, room);
    let what = b"The clock in the menu bar uses it. Whole hours; add one yourself in summer time.";
    lines::say(cv, shown.end + l.gap, what, Style::Hint, HINT);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    match code {
        KEY_UP | 0x6B => ctx.tz_off = (ctx.tz_off - 1).max(WEST),
        KEY_DOWN | 0x6A => ctx.tz_off = (ctx.tz_off + 1).min(EAST),
        _ => return default_key(code),
    }
    Outcome::Stay
}
