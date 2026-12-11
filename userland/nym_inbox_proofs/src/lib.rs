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
//! Host proofs for messages sealed to the address of a net.nym client. The
//! capsule payload, message and reply layers are compiled in as they
//! ship, laid out at the paths they have in the capsule.

extern crate alloc;

pub mod ack;
pub mod crypto;
pub mod message;
pub mod payload;
pub mod reply;
pub mod sphinx;

#[cfg(test)]
mod inbox_tests;
