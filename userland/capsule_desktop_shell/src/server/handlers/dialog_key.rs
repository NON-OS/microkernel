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

//! A key while a dialog or a menu is up belongs to it, in the order a press
//! is offered to them (`server/input/`): the dialog drawn on top answers
//! first, and the display input menu, a list, takes its own keys. Tab moves
//! between the buttons of a dialog, Enter presses the one with the ring, Esc
//! leaves things as they are; Esc closes an open menu.

use super::menu_key::menu_key;
use crate::server::repaint::repaint;
use crate::state::dialog_keys::Choice;
use crate::state::input_source_rule::Routed;
use crate::state::Context;

/// The prompts, in the order a key or a press is offered to them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    Attention,
    PowerOff,
    Live,
    Delete,
    Trust,
    Review,
    Consent,
    Package,
}

impl Prompt {
    /// An app prompt, drawn under the toasts; the system, the secure
    /// attention prompt and power off, are drawn over them.
    pub(crate) fn is_app(self) -> bool {
        !matches!(self, Prompt::Attention | Prompt::PowerOff)
    }
}

/// The prompt that is up and takes the keys and presses, which is the one
/// drawn.
pub(crate) fn up(ctx: &Context) -> Option<Prompt> {
    if ctx.trusted.attention.prompt() {
        Some(Prompt::Attention)
    } else if ctx.trusted.power_off.showing() {
        Some(Prompt::PowerOff)
    } else if ctx.pending.live_prompt.showing() {
        Some(Prompt::Live)
    } else if ctx.pending.pending_delete.showing() {
        Some(Prompt::Delete)
    } else if ctx.pending.trust_ask.is_some() {
        Some(Prompt::Trust)
    } else if ctx.pending.review_ask.is_some() {
        Some(Prompt::Review)
    } else if ctx.pending.pending_consent.is_some() {
        Some(Prompt::Consent)
    } else if ctx.pending.pending_pkg_install.is_some() {
        Some(Prompt::Package)
    } else {
        None
    }
}

/// Whether the key went to a dialog or a menu.
pub fn key(ctx: &mut Context, by: Routed, code: u32) -> bool {
    // The input menu is a list, not two buttons: it takes its own keys.
    if !ctx.trusted.attention.prompt() && super::input_menu::key(ctx, by, code) {
        return true;
    }
    let Some(which) = up(ctx) else {
        return menu_key(ctx, code);
    };
    let held = crate::render::prompts::cut(ctx);
    match ctx.dialog_focus.key_held(code, held) {
        Some(choice) => answer(ctx, by, which, choice),
        None => repaint(ctx),
    }
    true
}

pub(crate) fn answer(ctx: &mut Context, by: Routed, which: Prompt, choice: Choice) {
    match which {
        Prompt::Attention => super::attention::answer(ctx, choice),
        Prompt::PowerOff => super::power_off::answer(ctx, by, choice),
        Prompt::Live => super::live_prompt::answer(ctx, choice),
        Prompt::Delete => super::delete_prompt::answer(ctx, choice),
        Prompt::Trust => super::trust_key::key(ctx, choice),
        Prompt::Review => super::review_ask::key(ctx, choice),
        Prompt::Consent => super::consent::key(ctx, choice),
        Prompt::Package => super::pkg_consent::answer(ctx, choice),
    }
}
