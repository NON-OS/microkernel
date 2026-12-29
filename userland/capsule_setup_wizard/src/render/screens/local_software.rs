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

//! The one place a person lets this machine run software it installs.

use crate::render;
use crate::render::chrome::{self, Key};
use crate::render::widgets::rows::{self, Row};
use crate::server::step::{default_key, list_nav, Outcome};
use crate::state::Context;

const MODES: &[Row] = &[
    Row {
        name: b"Only N\xD8NOS software",
        value: b"Default",
        help: b"Programs you add from the store do not run.",
        about: b"",
        shut: false,
    },
    Row {
        name: b"Also software installed here",
        value: b"",
        help: b"Programs you add from the store run once this computer has proved them.",
        about: b"",
        shut: false,
    },
];

/// Shown when a boot that kept its answers asks again (`consent::again`).
const ASK_AGAIN: &[u8] =
    b"The consent on this disk no longer holds. Allow installed software again?";

/// Shown when the person asked in Settings for the question (`consent::mark`).
const ASKED: &[u8] = b"You asked in Settings to choose again. May programs you install run here?";

const AGAIN: &[Key] =
    &[("\u{2191}\u{2193}", "Choose"), ("Enter", "Confirm"), ("Esc", "Only NØNOS software")];

/// Shown while the consent given again is being kept (keep/sure.rs).
pub const KEEPING: &[u8] = b"Keeping your choice on this disk: it can take up to a minute.";

pub fn draw(ctx: &Context) {
    let (sub, keys): (&[u8], &[Key]) = if ctx.keeping.is_some() {
        (KEEPING, &[])
    } else if ctx.asked_in_settings {
        (ASKED, AGAIN)
    } else if ctx.asking_again.is_some() {
        (ASK_AGAIN, AGAIN)
    } else {
        (b"May programs you install run here?", chrome::LIST)
    };
    render::frame(ctx, b"Installed software", sub, keys);
    rows::choice(&mut render::canvas(ctx), MODES, ctx.local_sel as usize);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    if let Some(o) = list_nav(&mut ctx.local_sel, MODES.len() as u8, code) {
        return o;
    }
    default_key(code)
}
