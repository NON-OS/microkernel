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

//! What this wallet sent and received, kept sealed on this computer's disk
//! under a key only this wallet gets from the keyring. `file` is the sealed
//! file, `book` when it is written, trusted and forgotten, and `held` what
//! the window holds of it.

pub mod book;
pub mod chain;
mod disk;
pub mod file;
pub mod going;
pub mod held;
pub mod pool;
pub mod reading;
mod record;
pub mod seen;

pub use disk::{arrived, begin, forget, keep, open, renew};
pub use going::{all_going, ended, going, row, unlisted, Signed, UNLISTED, UNWRITTEN};
pub use held::{Held, Kept};
pub use seen::{Seen, Way};
