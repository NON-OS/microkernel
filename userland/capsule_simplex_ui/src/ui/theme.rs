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

//! The window's colours, from the theme the toolkit holds for this process,
//! which the skeleton keeps in step with the system's theme setting.
//!
//! Every ink is one of the toolkit's roles, which hold the 4.5:1 body floor
//! on its own grounds and on the accent washes over them, so they read on
//! the bubble we sent and the selected row as well (simplex_ui_proofs).
//! There's no placeholder grey under that floor: a time, a hint or a notice
//! is still something to read.

use nonos_toolkit::paint::mixer::mix;
use nonos_toolkit::theme::{roles, snapshot};

const OPAQUE: u32 = 0xFF00_0000;

pub struct Colors {
    pub ground: u32,
    pub pane: u32,
    pub text: u32,
    /// Secondary text: times, hints, notices, previews.
    pub muted: u32,
    /// Fills and edges in the accent; never text.
    pub accent: u32,
    /// Text in the accent's hue: a sender's name.
    pub accent_text: u32,
    pub rule: u32,
    /// The fill of a bubble we sent.
    pub sent: u32,
    /// The fill of the selected row in the list.
    pub selected: u32,
    /// Text on an accent fill.
    pub on_accent: u32,
    pub fail: u32,
}

fn tint(base: u32, accent: u32, a: u32) -> u32 {
    OPAQUE | mix(base, accent, a)
}

pub fn colors() -> Colors {
    let (t, r) = (snapshot(), roles());
    Colors {
        ground: t.background_argb,
        pane: t.surface_argb,
        text: t.text_argb,
        muted: r.muted.argb(),
        accent: t.accent_argb,
        accent_text: r.accent_text.argb(),
        rule: t.border_argb,
        sent: tint(t.surface_argb, t.accent_argb, 48),
        selected: tint(t.surface_argb, t.accent_argb, 28),
        on_accent: r.on_accent.argb(),
        fail: r.danger.argb(),
    }
}
