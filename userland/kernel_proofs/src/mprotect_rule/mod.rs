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

//! The rules of MkMprotect, from the kernel by path
//! (syscall/microkernel/memory/protect_rule.rs and consts.rs, mounted by
//! mmap_flags next to the constants they read), every protection against
//! every state of a page; the call bounds; the order the kernel takes its
//! steps in; the read of a range, in chunks; models of the lock of the
//! address space and its bounded claim; the call itself on a model
//! address space, with the calls a thread start makes; and the tick that
//! switches only from user mode.

#[path = "../../../../src/memory/paging/manager/api/relro_trim.rs"]
mod relro_trim;

mod bits_tests;
mod bound_tests;
mod chunk_tests;
mod claim_tests;
mod leaves_tests;
mod model;
mod model_rollback_tests;
mod model_step;
mod model_tests;
mod range_model;
mod range_tests;
mod relro_trim_tests;
mod rule_tests;
mod source_lock_tests;
mod source_tests;
mod space_model;
mod space_model_tests;
mod span_tests;
mod switch_user_tests;
mod thread_stack_tests;
