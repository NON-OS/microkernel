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

/// The trees no client may change: the signed capsule artifacts, the files
/// and programs the image lays under /usr and /bin (the standard library of
/// CPython, the shell), and the trust root of recon probe, whose keys decide
/// which scopes it accepts. vfs seeds them itself at boot, outside these
/// handlers. `/toolchains` is the mount of the tools partition, so a handle
/// opened there is never writable. A program that installs for a person, pip
/// among them, writes under the home of that person.
const READ_ONLY_ROOTS: [&str; 6] = [
    "/capsules",
    "/usr",
    "/bin",
    "/etc/nonos-recon",
    crate::pkg::ROOT,
    crate::store::toolchains::TOOLCHAINS,
];

/// Whether `path` is one of the read-only trees or lies inside one.
pub(crate) fn is_read_only(path: &str) -> bool {
    READ_ONLY_ROOTS.iter().any(|root| within(path, root))
}

/// Whether `path` is a directory that holds a read-only tree. Renaming or
/// removing it would move or delete that tree with it, so both are refused.
pub(crate) fn encloses_read_only(path: &str) -> bool {
    READ_ONLY_ROOTS.iter().any(|root| *root != path && (path == "/" || within(root, path)))
}

/// The read-only trees whose records a disk holds on purpose: the installer
/// writes /capsules, /usr and /bin there in the store it lays, and /pkg is a
/// drive.
const KEPT_ON_DISK: [&str; 4] = ["/capsules", "/usr", "/bin", crate::pkg::ROOT];

/// Whether a record on disk named `name` stands in a read-only tree no record
/// is written to, such as /etc/nonos-recon: one persisted before the handlers
/// refused it would come back at every boot, so the boot load leaves it out.
/// The load has already refused every name that is not normalized.
pub(crate) fn never_staged(name: &str) -> bool {
    is_read_only(name) && !KEPT_ON_DISK.iter().any(|root| within(name, root))
}

fn within(path: &str, root: &str) -> bool {
    path == root || path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'))
}
