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

//! Where the sealed list of release roots is kept: beside the lock record,
//! in the one tree of the store the shell owns (capsule_vfs
//! store/owned/trees.rs, `/nonos/lock`). No other capsule reaches the file,
//! and vfs walks that tree ahead of the rest of the store at boot
//! (blk/load/early.rs), so the list is there as early as the lock record.

/// The directories the file sits under, made before each write.
pub const DIRS: [&[u8]; 2] = [b"/nonos", b"/nonos/lock"];

/// The sealed list, always under this one name.
pub const PATH: &[u8] = b"/nonos/lock/release-roots.sealed";
