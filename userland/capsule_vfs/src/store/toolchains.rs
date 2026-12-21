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

//! `/toolchains`, where vfs mounts the bundles of the tools partition read
//! only (adr/0024). No store entry may stand there: the request gate refuses
//! every write under it (server/fs_gate/read_only.rs), a handle opened there
//! is never writable (handlers/path/is_read_only.rs), and a record a disk
//! holds under it is never loaded (fdtable/packages.rs).

pub const TOOLCHAINS: &str = "/toolchains";

/// Whether `path` is `/toolchains` or below it, however a record on disk
/// spells it (`//toolchains`, `/./toolchains`); never a name that only
/// begins with the same bytes, such as /toolchainsx.
pub fn under(path: &str) -> bool {
    let first = path.split('/').find(|part| !part.is_empty() && *part != ".");
    first == TOOLCHAINS.strip_prefix('/')
}
