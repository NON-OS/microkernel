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

//! The proof of a private payment while it is made: on this computer, as
//! far as the prover says it has come, or for how long it has run. Nothing
//! is signed or sent while it runs.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{OFF, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, text};
use crate::wallet::look::shapes::fill;
use crate::wallet::state::State;

/// Nothing is proved, signed or sent for this wallet now: the form may be
/// typed in.
pub fn idle(state: &State) -> bool {
    crate::wallet::screen::shield::pool_review::idle(state)
}

/// A call proved and held whose review is not on show: it can be reviewed
/// again on fresh readings.
pub fn stalled(state: &State) -> bool {
    crate::wallet::shield::pool_place::stalled(state)
}

/// The proof under way from `y`, `w` wide; the y under it, or `y`.
pub fn proving(state: &State, fb: &mut PaintBuffer, x: u32, y: u32, w: u32) -> u32 {
    if state.shield_ui.waiting.is_none() {
        return y;
    }
    let job = &state.shield_ui.job;
    plain(fb, x, y, Kind::Label, "Making the proof on this computer");
    let mut y = y + line(Kind::Label) + px(8);
    let said = match (&job.phase, job.permille) {
        (Some(p), Some(k)) => {
            format!("{p}, {}%. {} s so far. Nothing is signed or sent yet.", k / 10, job.elapsed_s)
        }
        _ => format!("{} s so far. Nothing is signed or sent yet.", job.elapsed_s),
    };
    text(fb, x, y, Kind::Body, &said, SOFT);
    y += line(Kind::Body) + px(10);
    let bar = Rect::new(x, y, w, px(6));
    fill(fb, bar, OFF);
    if let Some(k) = job.permille {
        fill(fb, Rect::new(x, y, w * u32::from(k.min(1000)) / 1000, bar.h), TEXT);
    }
    y + bar.h + px(24)
}
