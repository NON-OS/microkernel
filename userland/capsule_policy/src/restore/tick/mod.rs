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

//! Asking vfs, between requests, whether setup kept anything.
//!
//! vfs loads the store from disk after this service has started, setup and
//! Settings' records ahead of the rest, and until it has them a missing file
//! proves nothing. So the server loop calls in here between
//! requests, at most every quarter second, one ask each time, each bounded so
//! the loop is never held past the wait of a client, and it stops once vfs has
//! settled: the answers are restored, or there were none to restore.

mod ask;
mod shown;
mod wait;

pub use wait::{settled, store_whole, tick};
