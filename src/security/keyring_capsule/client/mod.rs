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

//! The keyring capsule kernel-side client: store, retrieve, delete, lock,
//! unlock, count and metadata calls, each gated on `CAP_KEYRING` and sent as
//! an IPC round trip.

mod count;
mod delete;
mod errno;
mod lock;
mod metadata;
mod retrieve;
mod seq;
mod store;
mod transport;
mod unlock;

pub(super) use transport::REPLY_INBOX;

pub use count::count;
pub use delete::delete;
pub use lock::lock;
pub use metadata::metadata;
pub use retrieve::retrieve;
pub use store::store;
pub use unlock::unlock;
