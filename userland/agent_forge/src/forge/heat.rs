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

/// How warm the answers of an attempt are sampled: the first cold, a retry warm,
/// and hotter once the task has made a change it already failed with, since
/// a small model asked again at the same warmth tends to give the same code
/// (bench9 08-reverse-lines, one script three times at 0.7). The seed
/// still makes each answer repeatable.
pub fn heat(attempt: u16, repeats: u8) -> u32 {
    match (attempt, repeats) {
        (1, _) => 0,
        (_, 0) => 700,
        _ => 1000,
    }
}
