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

// The pure files of the stage books, in the module shape of the kernel
// (capsule_load/stage/): kernel.rs and calls.rs, which reach the kernel, are
// left out, and host.rs stands in for them.

#[path = "../../../../src/syscall/microkernel/capsule_load/stage/account.rs"]
pub(crate) mod account;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/books.rs"]
pub(crate) mod books;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/books_claim.rs"]
mod books_claim;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/books_end.rs"]
mod books_end;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/books_run.rs"]
pub(crate) mod books_run;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/books_work.rs"]
mod books_work;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/entry.rs"]
pub(crate) mod entry;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/flow.rs"]
pub(crate) mod flow;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/flow_call.rs"]
pub(crate) mod flow_call;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/flow_take.rs"]
pub(crate) mod flow_take;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/hands.rs"]
pub(crate) mod hands;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage/work.rs"]
pub(crate) mod work;
