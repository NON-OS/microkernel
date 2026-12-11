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
//! A name the store may ask for: the same rule a nonos dev manifest holds a
//! name to, so it can only ever be an app folder of one word, never a path.

/// As nonos_dev NAME_MAX.
pub const NAME_MAX: usize = 32;

/// One to 32 bytes of lower case letters, digits and dashes.
pub fn valid(name: &[u8]) -> bool {
    let ok = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-';
    (1..=NAME_MAX).contains(&name.len()) && name.iter().all(ok)
}
