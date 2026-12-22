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

//! Whether one proximity domain can reach another at all, by the SLIT
//! distance between them.

use super::numa::NumaDistances;
use super::table::Slit;

impl NumaDistances {
    pub fn is_reachable(&self, from: usize, to: usize) -> bool {
        self.distance(from, to).map(|d| d != Slit::UNREACHABLE).unwrap_or(false)
    }
}
