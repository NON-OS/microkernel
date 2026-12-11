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

//! The length of a file, and hints about reading it: ftruncate, truncate,
//! fadvise64 and readahead.

/*
 * The length of a file: ftruncate and truncate; and fadvise, which is only
 * advice.
 */

mod advice;
mod ahead;
mod truncate;

pub(crate) use advice::resize;
pub use advice::{fadvise64, readahead};
pub use truncate::{ftruncate, truncate};
