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

//! One of the rows the compositor holds, on Accessibility or the displays'
//! on Appearance: its value now.

use crate::settings::access::text::value as access_value;
use crate::settings::schema::access_knob::Knob;
use crate::settings::state::State;

/// The value the row of `k` shows now, a display's on Appearance or an
/// access setting's; drawn, wrapped and measured as any other row is
/// (row.rs), so a long value wraps whole rather than ending in an ellipsis.
pub fn value(state: &State, k: Knob) -> &'static str {
    match k.on_screens() {
        true => crate::settings::screens::text::value(&state.screens, k),
        false => access_value(&state.access, k),
    }
}
