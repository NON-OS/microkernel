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

//! Stands in for the capsule's `ui/row.rs`, which draws each row through the
//! live values the host does not have. The walker asks it only how tall a
//! row's wrapped lines stand; here every row is its band, as at the usual
//! text size, where no row wraps. settings_screen_proofs mounts the real
//! file and holds every row whole, wrapped, at every text size.

use super::super::schema::rows::Row;
use super::super::state::State;

/// No row's lines stand taller than its band here.
pub fn height(_: &State, _: &Row, _: u32) -> u32 {
    0
}
