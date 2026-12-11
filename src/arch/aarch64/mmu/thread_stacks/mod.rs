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

//! Thread kernel stacks in the stack window (stack_window.rs). Each takes a
//! slot past the CPU stacks' tables, the same 64 KiB aligned slot with the
//! same 32 KiB mapped in its lower half, so the stack of a thread runs off its
//! bottom into unmapped space and the bit test of the exception entry catches it
//! as it does those of a CPU. Its pages are frames of their own, zeroed before they
//! are mapped and after they are unmapped, and the level 3 tables under the
//! slots come from frames as slots first need them and stay for reuse.

mod error;
mod frames;
mod slots;
mod stack;

pub use error::ThreadStackError;
pub use slots::{thread_stacks_in_use, THREAD_SLOTS};
pub use stack::{alloc_thread_stack, free_thread_stack};
