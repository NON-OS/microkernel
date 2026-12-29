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

//! Processes: the control block, address spaces, capabilities, the
//! scheduler, exit and the foreign-code host.

pub mod accounting;
pub mod address_space;
pub mod api;
pub mod caps;
pub mod caps_envelope;
pub mod context;
pub mod core;
pub mod exit;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub mod foreign;
#[cfg(target_arch = "riscv64")]
#[path = "foreign_absent.rs"]
pub mod foreign;
pub mod job;
pub mod mmap_va;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub mod redirect;
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
#[path = "redirect_absent.rs"]
pub mod redirect;
pub mod scheduler;
pub mod signal;
pub mod stdio_route;
/// A program that stopped reading its messages, named on serial; a
/// development kernel alone builds it.
#[cfg(feature = "nonos-dev-attest")]
pub mod stuck;
pub mod userspace;

pub use context as nonos_context;
pub use context::CpuContext;
pub use core as nonos_core;
pub use core::argv_bound::ARGV_BYTES_MAX;
pub use core::set_argv;
pub use core::{
    allocate_tid, clear_fpu_state, clear_interrupt_context, create_process, current_is_local_build,
    current_is_rooted, current_pid, current_process, current_process_id, file_root,
    get_process_table, has_saved_fpu_state, init_fpu, init_process_management, ipc_peers_of,
    is_local_build, mark_local_build, mark_tool_namespace, restore_fpu_state, rooted,
    save_fpu_state, save_interrupt_context, set_ipc_peers, set_stdio_routes, sign_holder,
    started_by, stderr_route, stdin_route, stdout_route, tool, tool_namespace, tool_tree, Pid,
    Priority, ProcessControlBlock, ProcessCredentials, ProcessManagementStats, ProcessMemoryInfo,
    ProcessState, ProcessTable, ThreadGroup, CURRENT_PID, INTERRUPT_SAVED_CONTEXTS,
    INTERRUPT_SAVED_FPU_STATES, PROCESS_TABLE,
};

pub use api::{
    exit_status, get_parent_pid, get_process, list_all_pids, terminate_current_with_signal,
    terminate_process_on_fault, with_process, with_process_mut,
};
