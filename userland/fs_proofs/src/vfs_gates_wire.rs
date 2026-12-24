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

//! The four gates of a request in the order gates.rs asks them, mounted in
//! the module shape they compile against in the capsule, so the proofs run
//! the gates vfs ships over the kernel answer of the shim.

// The fs_gate of the capsule: the pure gates and the siblings they name.
#[path = "vfs_four_gates_tests.rs"]
mod four_gates_tests;
#[path = "vfs_gates_fs_gate.rs"]
mod fs_gate;
#[path = "../../capsule_vfs/src/server/gates.rs"]
mod gates;
#[path = "vfs_gates_order_tests.rs"]
mod gates_order_tests;
#[path = "vfs_sender_zero_tests.rs"]
mod sender_zero_tests;
#[path = "vfs_start_errno_tests.rs"]
mod start_errno_tests;
