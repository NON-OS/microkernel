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

use nonos_app_skeleton::PaintBuffer;
use nonos_policy_proto::Field;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use crate::settings::qwen_tier::shown;
use crate::settings::state::{current_field, FieldValue, State};

use super::bytes::as_str;
use super::control_str::paint_plain;
use super::control_value::{number_text, string_text};
use super::metrics::metrics;

pub fn paint_number(
    fb: &mut PaintBuffer,
    value: FieldValue,
    right: u32,
    screen_y: i32,
    row_h: u32,
) {
    match number_text(value) {
        Some(v) => paint_plain(fb, v.as_str(), right, screen_y, row_h),
        None => paint_plain(fb, "--", right, screen_y, row_h),
    }
}

pub fn paint_string(
    fb: &mut PaintBuffer,
    state: &State,
    field: Field,
    value: &FieldValue,
    right: u32,
    screen_y: i32,
    row_h: u32,
) {
    let editing = state.editing && current_field(state) == Some(field);
    let px = metrics().body_px;
    let top = text::centre_top(0, row_h, px) + screen_y;
    let r = roles();
    let fg = if editing { r.accent } else { r.text_2 };
    match string_shown(state, field, value) {
        Some(b) => text::right(fb, right, top, as_str(b), fg, px),
        None => text::right(fb, right, top, "--", r.muted, px),
    };
}

/// What a text row shows: the value being typed, the stored one, or, for the
/// Qwen row, the tier's name, which with nothing set is the tier qwen runs.
pub fn string_shown<'a>(state: &'a State, field: Field, value: &'a FieldValue) -> Option<&'a [u8]> {
    let editing = state.editing && current_field(state) == Some(field);
    let b = string_text(state, value, editing)?;
    Some(if field == Field::QwenTier { shown(b) } else { b })
}
