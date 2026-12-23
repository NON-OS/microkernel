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

//! How much of a row right end the control of a field takes, measured as the
//! painters draw it, so the row label and note end short of the value
//! rather than running under it.

use nonos_policy_proto::{
    enum_table, kind_of, Field, KIND_BOOL, KIND_I8, KIND_STR, KIND_U64, KIND_U8,
};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::widgets::text;

use crate::settings::schema::read_only;
use crate::settings::state::{cached_value, FieldValue, State};

use super::bytes::as_str;
use super::control::NUMBER_GAP;
use super::control_field::string_shown;
use super::control_str::{bool_text, CHOICE_END};
use super::control_value::{choice_text, number_text};
use super::metrics::metrics;

/// The width, from the right edge of the row, that `field` control covers.
pub fn room(state: &State, field: Field) -> u32 {
    let (m, s) = (metrics(), scale());
    let value = cached_value(state, field);
    let w = |t: &str| text::width(t, m.body_px);
    let or_dash = |t: Option<&str>| w(t.unwrap_or("--"));
    let number = |v: FieldValue| or_dash(number_text(v).as_ref().map(|b| b.as_str()));
    match kind_of(field) {
        KIND_BOOL if read_only(field) => w(bool_text(value)),
        KIND_BOOL => m.switch_w,
        KIND_U8 if enum_table(field).is_some() => {
            let words = choice_text(field, value);
            s.px(CHOICE_END) + or_dash(words.as_ref().map(|b| b.as_str()))
        }
        KIND_U8 => m.slider_w + s.px(NUMBER_GAP) + number(value),
        KIND_I8 => number(value),
        KIND_STR => or_dash(string_shown(state, field, &value).map(as_str)),
        KIND_U64 => w(&super::control_value::u64_text(field, value)),
        _ => 0,
    }
}
