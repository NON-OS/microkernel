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

//! The kept homes' keys as the keyring holds them, with no I/O
//! (capsule_keyring/src/home/): the seals, the master, and the answer to
//! the personality's two operations.

#[path = "../../../capsule_keyring/src/home/answer.rs"]
pub mod answer;
#[path = "../../../capsule_keyring/src/home/homes.rs"]
pub mod homes;
#[path = "../../../capsule_keyring/src/home/rule.rs"]
pub mod rule;
#[path = "../../../capsule_keyring/src/home/seal.rs"]
pub mod seal;

pub use homes::Homes;
