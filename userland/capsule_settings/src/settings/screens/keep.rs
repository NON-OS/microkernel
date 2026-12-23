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

//! What a change on the displays' rows is kept as, so the shell puts it back
//! at the next start (its server/display_replay.rs): the arrangement as
//! DisplayLayout, a display's scale as DisplayScaleN.

use nonos_policy_proto::displays::SCALE_FIELDS;
use nonos_policy_proto::Field;

use super::arrange::{ScreenPage, OUTPUTS, SCALES};
use crate::settings::schema::access_knob::Knob;

/// The field and value `knob`'s change on `page` is kept as; None for a row
/// that keeps nothing, or a scale the compositor would not take.
pub fn kept(page: &ScreenPage, knob: Knob) -> Option<(Field, u8)> {
    match knob {
        Knob::Arrange => Some((Field::DisplayLayout, page.shown.extend as u8)),
        Knob::Scale => {
            let o = page.output.min(OUTPUTS - 1);
            let q = page.shown.chosen[o as usize];
            SCALES.contains(&q).then_some((SCALE_FIELDS[o as usize], q as u8))
        }
        _ => None,
    }
}
