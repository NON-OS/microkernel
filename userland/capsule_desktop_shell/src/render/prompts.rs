// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The prompt that is up, drawn as the shared `Dialog` over the whole chrome
//! layer. The paint pass, the pointer light and the click all build it
//! here from the same words, so a button lights and draws where a press on
//! it lands.

use alloc::string::String;
use core::sync::atomic::{AtomicBool, Ordering};

use nonos_libc::slice::debug_held::debug_line_if_held;
use nonos_toolkit::widgets::{Dialog, Rect};

use super::menu_view::bounds;
use super::prompt_buttons::{armed, Buttons};
use super::prompt_view::{draw, lit as view_lit};
use super::surface::surface;
use super::whole_prompt::{held, holds, whole};
use crate::server::handlers::dialog_key::{up, Prompt};
use crate::state::dialog_keys::Choice;
use crate::state::Context;

/// The title of a prompt, its body, and its two buttons, the one that acts first.
/// With `warn_cut`, the prompt must be read whole: its body takes every line
/// the screen holds, and a prompt the panel still cuts says so in a warning
/// note and holds its acting button.
pub(super) struct Words {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) buttons: Buttons,
    pub(super) warn_cut: Option<&'static str>,
}

impl Words {
    fn dialog(&self, at: Rect) -> Dialog<'_> {
        let d = Dialog::new(&self.title).body(&self.body).buttons(&self.buttons);
        let d = d.armed(armed(&self.buttons));
        match self.warn_cut {
            Some(note) => whole(d, note, at),
            None => d,
        }
    }

    /// The dialog as drawn and lit: one that must be read whole holds its
    /// acting button, disabled, while it is cut.
    fn seen(&self, at: Rect) -> Dialog<'_> {
        let d = self.dialog(at);
        if self.warn_cut.is_some() {
            held(d, at)
        } else {
            d
        }
    }
}

fn shown(ctx: &Context) -> Option<(Prompt, Words, Rect)> {
    let which = up(ctx)?;
    let words = match which {
        Prompt::Attention => Some(super::attention::words()),
        Prompt::PowerOff => Some(super::power_off::words()),
        Prompt::Live => Some(super::live_prompt::words()),
        Prompt::Delete => super::delete_prompt::words(ctx),
        Prompt::Trust => super::trust_prompt::words(ctx),
        Prompt::Review => super::review_prompt::words(ctx),
        Prompt::Consent => super::consent::words(ctx),
        Prompt::Package => super::pkg_consent::words(ctx),
    }?;
    Some((which, words, bounds(ctx.width, ctx.height)))
}

/// Paints the prompt that is up when `here` takes it, ringing the button the
/// keyboard is on unless it is the acting one, drawn disabled while the
/// prompt holds it. The chrome calls it at the depth of each prompt.
pub fn paint(ctx: &Context, here: fn(Prompt) -> bool) {
    let Some((_, words, at)) = shown(ctx).filter(|(which, ..)| here(*which)) else {
        return;
    };
    let focus = if ctx.dialog_focus.focused() == Choice::Act { 0 } else { 1 };
    draw(&mut surface(ctx), words.seen(at).focus(focus), at, &ctx.prompt_pointer);
    said_cut(ctx);
}

/// Whether the prompt painted last left words out, so a run of paints of
/// one prompt says it once.
static LEFT_OUT: AtomicBool = AtomicBool::new(false);

/// Says on the held log, once each time it begins, that the prompt up
/// leaves words out on this screen at this text size: a booted run reads
/// from it that every word of every prompt was drawn.
fn said_cut(ctx: &Context) {
    let cut = !says_all(ctx);
    if cut && !LEFT_OUT.swap(true, Ordering::Relaxed) {
        let _ = debug_line_if_held(b"[PROMPT] the prompt up leaves words out at this size");
    }
    if !cut {
        LEFT_OUT.store(false, Ordering::Relaxed);
    }
}

/// Where the prompt that is up is drawn, as x, y, width and height.
pub fn panel(ctx: &Context) -> Option<(u32, u32, u32, u32)> {
    let (_, words, at) = shown(ctx)?;
    let p = words.seen(at).panel(at);
    Some((p.x, p.y, p.w, p.h))
}

/// The prompt that is up, and the index of its button under the point.
pub fn hit(ctx: &Context, x: i32, y: i32) -> Option<(Prompt, Option<usize>)> {
    let (which, words, at) = shown(ctx)?;
    Some((which, words.dialog(at).hit(at, x, y)))
}

/// Whether the prompt that is up holds its acting button: it must be read
/// whole, as the capability list of the package consent and the name of
/// the app or item a prompt acts on must, and the `Dialog` drawn here still
/// leaves a word out. Approve then answers nothing.
pub fn cut(ctx: &Context) -> bool {
    shown(ctx)
        .is_some_and(|(_, words, at)| words.warn_cut.is_some() && holds(&words.dialog(at), at))
}

/// Whether the prompt that is up draws every word it holds, its title and
/// its body, on the canvas and at the text size in force; false with none up.
pub fn says_all(ctx: &Context) -> bool {
    shown(ctx).is_some_and(|(_, words, at)| words.seen(at).whole(at))
}

/// The buttons the pointer hovers of the shell and holds on the prompt that is up.
pub fn lit(ctx: &Context) -> (Option<usize>, Option<usize>) {
    shown(ctx)
        .map_or((None, None), |(_, words, at)| view_lit(&words.seen(at), at, &ctx.prompt_pointer))
}
