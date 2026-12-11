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

//! x86_64 fault diagnostics: GDT dump, trap frame dump with its page walk,
//! the fatal notice, and, under `nonos-user-entry-proof`, the user entry
//! assertion.

mod cpl;
mod dump_gdt;
mod dump_trap;
mod fatal_notice;
#[cfg(feature = "nonos-user-entry-proof")]
mod user_proof;
mod walk_fault;

pub use dump_gdt::dump_gdt;
pub use dump_trap::dump_trap;
pub use fatal_notice::{emit_fatal_notice, emit_fatal_notice_nolock};
#[cfg(feature = "nonos-user-entry-proof")]
pub use user_proof::assert_user_entry;
