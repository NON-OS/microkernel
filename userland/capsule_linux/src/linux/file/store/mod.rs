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

//! Every store operation this personality makes for a guest.

mod bytes;
mod list_fail;
mod listed;
mod missing;
mod names;
pub mod pack;
mod packed;
mod page_shelf;
mod page_shelf_trim;
mod pages;
mod stream;

pub use bytes::{hash, read, HashFault};
pub use list_fail::dir_errno;
pub use names::{list, open, stat, stat_full, write};
pub use packed::packed_found;
pub use stream::Stream;
