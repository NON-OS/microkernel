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
//! Whether the store could not read what an earlier boot kept. Asked of the
//! store, which knows of every change, one made outside Settings too.

use nonos_policy_proto::Field;

use super::op_get::op_get;
use crate::settings::state::cache::FieldValue;
use crate::settings::state::State;

/// Ask, and whether the answer is another than before. No answer leaves it.
pub fn reread(state: &mut State) -> bool {
    let was = state.kept_refused;
    if let Ok(FieldValue::Bool(now)) = op_get(state.policy_port, Field::KeptRefused) {
        state.kept_refused = now;
    }
    state.kept_refused != was
}
