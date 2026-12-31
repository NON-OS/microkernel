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

//! The kept homes' master key, as the keyring holds it: sealed in the lock
//! blob always, open in memory only from a right check to the next lock
//! (OP_LOCK_SHUT), and wiped there. The personality's run role asks a
//! listing's key of it (handlers.rs); nothing else reaches it.

mod answer;
mod handlers;
mod homes;
pub mod rule;
pub mod seal;

pub use answer::{may_ask, past_homes};
pub use handlers::handle;
pub use homes::Homes;
