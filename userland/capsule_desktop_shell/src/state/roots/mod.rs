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

//! The kept release roots as the shell holds them, with no I/O: where the
//! sealed list lives, what the store shows of it at start, the check
//! before the first write, the one way it is written, what each answer of
//! the keyring does, and how often the shell asks. The server drives
//! these (server/roots/). The bytes are carried and compared as bytes,
//! never trusted: the shell holds no key, and the kernel seal is the only
//! check. Only the words of a toast read the roots in a list (removed.rs).

pub mod files;
pub mod found;
pub mod keep;
pub mod pace;
pub mod place;
pub mod removed;
pub mod seen;
pub mod standing;
pub mod step;
pub mod toast;
pub mod words;

pub use files::{Files, Read, Size};
pub use found::find;
pub use keep::keep;
pub use removed::removal_waits;
pub use standing::{Boot, Roots};
pub use step::{carried, step, Step};
