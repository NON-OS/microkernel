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
//! libc `slice` as far as artifacts.rs names it: the real spawn.rs, over
//! the host stand-in for the syscall bridge.

#[path = "../../../libc/src/slice/spawn.rs"]
pub mod spawn;

#[cfg(feature = "nonos-staged-load")]
pub mod service {
    pub use crate::maps::mmap_fresh;
}
