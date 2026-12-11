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

//! A package drive mounted read-only under a directory such as /pkg: paths
//! inside it resolved through its symbolic links, files opened by handle,
//! read through the reader cache of checked chunks, stat and listing. The
//! vfs wires it to the drive read of the kernel; nothing here writes.

mod handles;
mod list;
mod resolve;
mod types;

pub use handles::Mount;
pub use types::{MountError, Stat, Whence, HANDLES, PER_OWNER};
