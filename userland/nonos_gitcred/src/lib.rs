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

//! Git credentials as the keyring keeps them: a token for one host and one
//! path prefix, bound to one workbench, released only to the terminal, only
//! while consent for it holds, and never written anywhere in the clear.
//!
//! Pure: the keyring supplies who is asking, the day, and the sealing; this
//! crate decides. Every rule here is exercised on the host (tests/).

#![no_std]

extern crate alloc;

pub mod client;
pub mod entry;
pub mod field;
pub mod index;
pub mod plain;
pub mod table;
pub mod wipe;
pub mod wire;

pub use entry::Entry;
pub use field::{split_path, FieldError};
pub use table::{Asker, Refusal, Table, SLOTS};
