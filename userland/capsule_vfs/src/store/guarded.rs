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

//! The trees of the store only the Linux personality reaches, as a rule on
//! stored paths. The request gate (server/fs_gate) asks it of every path a
//! request names; the store asks it of every node a walk over more than one
//! path would count, sort, cap or show (fdtable/shown.rs).

/// The guarded trees, matched as whole path components.
pub const GUARDED: [&str; 2] = ["/linux-home", "/linux-private"];

/// Whether the normalized `path` is a guarded tree or inside one; never a
/// name that only begins with the same bytes, such as /linux-homes.
pub fn guarded(path: &str) -> bool {
    GUARDED.iter().any(|tree| match path.strip_prefix(tree) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    })
}
