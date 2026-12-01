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

//! The system's prompt and the hidden screen, drawn last in the chrome so
//! nothing of the shell's covers them; the chrome is then in the trusted
//! band, so nothing of any window's does either. The prompt is the shared
//! `Dialog` (render/prompts.rs).

use super::fill::fill_rect;
use super::prompt_buttons::HIDE;
use super::prompts::Words;
use super::text_aa::text_aa;
use crate::render::ui_font::{line_h, px, TITLE_PX, UI_PX};
use crate::server::handlers::dialog_key::Prompt;
use crate::state::Context;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

const TITLE: &str = "Secure attention";
const NOTE: &str = "Only the system shows this: no window can draw over it or answer it.";
const MARGIN_LOGICAL: u32 = 20;

pub(super) fn words() -> Words {
    Words { title: TITLE.into(), body: NOTE.into(), buttons: HIDE, warn_cut: None }
}

pub fn paint(ctx: &Context) {
    if ctx.trusted.attention.hidden() {
        return paint_hidden(ctx);
    }
    super::prompts::paint(ctx, |p| p == Prompt::Attention);
}

/// The whole screen covered in the theme's opaque ground, and the one way
/// back said plainly.
fn paint_hidden(ctx: &Context) {
    let r = roles();
    let whole = (0, 0, ctx.width, ctx.height);
    fill_rect((ctx.backing_va, ctx.stride, ctx.width, ctx.height), whole, r.bg.argb());
    let (m, mid) = (px(MARGIN_LOGICAL), ctx.height / 2);
    let room = ctx.width.saturating_sub(m * 2) as i32;
    let said = |s: &'static str, size: f32| text::clip_by(s, room, |t| measure(t, size));
    let title = said("Screen hidden", TITLE_PX);
    text_aa(ctx, m, mid.saturating_sub(line_h(TITLE_PX)), title, r.text.argb(), TITLE_PX);
    let note = said("Press Ctrl+Alt+Delete to show it.", UI_PX);
    text_aa(ctx, m, mid + line_h(UI_PX) / 2, note, r.muted.argb(), UI_PX);
}

fn measure(t: &str, size: f32) -> i32 {
    super::measure_aa::measure_aa(t, size) as i32
}
