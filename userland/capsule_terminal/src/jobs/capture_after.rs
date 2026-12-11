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

//! What takes the output of a capture in place of a file: a command that does
//! more with what a program wrote than keep it (`nonos dev build`).

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::command::output::Output;

/// What a command does with all a program wrote, once it has ended.
pub trait After {
    /// `held` is everything the program wrote, `status` how it ended; false
    /// when what was asked was not done.
    fn done(self: Box<Self>, owner: u32, held: Vec<u8>, status: i32, out: &mut Output<'_>) -> bool;
}
