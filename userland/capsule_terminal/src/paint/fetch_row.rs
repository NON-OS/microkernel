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

//! The splash panel's measures, and how one labelled fact row is drawn.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

use crate::term::theme::types::Theme;

// Breathing room between the titlebar and the top of the banner. Anchored to
// the body rect so the art starts inside the content area, not butted against
// the chrome above it.
pub(super) const BANNER_PAD: u32 = 14;
pub(super) const RULE_W: u32 = 300;
pub(super) const INFO_PX: f32 = 14.0;
pub(super) const ROW: u32 = 20;
/// Where each fact's value starts, past its label.
const VALUE_X: u32 = 96;

/// `logical` pixels at the display scale, as a signed offset.
pub(super) fn lp(logical: u32) -> i32 {
    scale().px(logical) as i32
}

pub(super) fn row(fb: &mut PaintBuffer, x: i32, y: i32, label: &str, value: &str, t: &Theme) {
    let px = scale().font(INFO_PX);
    let _ = fb.text_ttf_mono(x, y, label, t.accent, px);
    let _ = fb.text_ttf_mono(x + lp(VALUE_X), y, value, t.fg, px);
}
