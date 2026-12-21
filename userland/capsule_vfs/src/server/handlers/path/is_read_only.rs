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

/// The trees no client may change: the signed capsule artifacts, and the
/// the trust root of recon probe, whose keys decide which scopes it accepts. vfs
/// seeds both itself at boot, outside these handlers. `/toolchains` is the
/// mount of the tools partition, so a handle opened there is never writable.
const READ_ONLY_ROOTS: [&str; 4] =
    ["/capsules", "/etc/nonos-recon", crate::pkg::ROOT, crate::store::toolchains::TOOLCHAINS];

/// Whether `path` is one of the read-only trees or lies inside one.
pub(crate) fn is_read_only(path: &str) -> bool {
    READ_ONLY_ROOTS.iter().any(|root| within(path, root))
}

/// Whether `path` is a directory that holds a read-only tree. Renaming or
/// removing it would move or delete that tree with it, so both are refused.
pub(crate) fn encloses_read_only(path: &str) -> bool {
    READ_ONLY_ROOTS.iter().any(|root| *root != path && (path == "/" || within(root, path)))
}

fn within(path: &str, root: &str) -> bool {
    path == root || path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'))
}
