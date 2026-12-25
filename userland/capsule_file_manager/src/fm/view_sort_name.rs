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

use core::cmp::Ordering;

use super::entries::Entry;

/// By label, ignoring ASCII case, compared a byte at a time so a sort of a
/// large directory makes no string per comparison.
pub fn by_name(a: &Entry, b: &Entry) -> Ordering {
    fn fold(e: &Entry) -> impl Iterator<Item = u8> + '_ {
        e.label.bytes().map(|c| c.to_ascii_lowercase())
    }
    fold(a).cmp(fold(b))
}
