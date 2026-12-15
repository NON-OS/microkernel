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

//! `MkProcSpawn(req_ptr)`: start a signed program as the child of the caller.
//!
//! The caller holds `ProcessSpawn` and hands the kernel the program four
//! signed files, the capabilities it asks for the child, and the start blob
//! the child reads back as its argument vector. The kernel verifies those
//! exact bytes as any capsule load does, bounds the child strictly inside the
//! caller, and returns the pid of the child. The caller then feeds its stdin with
//! `MkProcInput`, drains its output with `MkProcOutput` and collects its
//! status with `MkWait`, all of which already answer only the parent.

mod call;
mod copy;
mod errno;
mod form;
mod local;
mod named;
mod request;
mod start_form;
mod tool;

pub use call::sys_proc_spawn;
