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
crate::arch::acpi_only! { pub mod acpi; }
crate::arch::acpi_only! { else #[path = "acpi_absent.rs"] pub mod acpi; }
pub mod app_install;
pub mod app_install_status;
pub mod app_launch;
pub mod app_uninstall;
pub mod apple_hid_read;
pub mod attest;
pub mod attest_doc;
pub mod attest_entries;
pub mod attest_policy;
pub mod battery;
mod boot_attest;
pub mod boot_census;
pub mod boot_framebuffer;
pub mod capability;
pub mod caps_of;
pub mod capsule_load;
pub mod capsule_verify;
pub mod data;
pub mod debug;
#[cfg(feature = "nonos-user-entry-proof")]
pub mod debug_diag;
pub mod dev_grant;
pub mod device;
mod device_list;
pub(crate) mod device_proof;
pub mod dispatch;
#[cfg(feature = "nonos-user-entry-proof")]
pub mod dispatch_trace;
pub mod dma;
pub mod drive_proof;
mod drive_proof_rule;
pub mod drive_read;
pub mod enrol_dev_root;
pub mod enrol_local_root;
pub mod errnos;
pub mod family_fact;
pub mod futex;
pub mod hv_backdoor;
pub mod hv_vmbus;
pub mod install_source;
mod install_source_approval;
mod install_source_in_use;
mod install_source_instance;
mod install_source_kinds;
pub mod install_source_modules;
mod install_source_records;
pub mod install_source_window;
pub mod ipc;
pub mod irq;
pub mod job;
pub mod job_decide;
mod keeping;
pub mod kill;
mod kill_rule;
pub mod local_consent;
mod local_image;
pub mod local_sign;
pub mod local_verify;
pub mod log_tail;
pub mod memory;
pub mod mmio;
pub(crate) mod narrow;
pub mod numbers;
pub mod pci;
pub mod pio;
pub mod private_write;
pub mod proc_output;
pub mod proc_spawn;
pub mod proc_stdin;
pub mod process;
pub mod procstat;
mod procstat_boot;
pub mod procstat_codes;
pub mod procstat_entry;
pub mod procstat_fill;
pub mod procstat_header;
pub mod procstat_header_fill;
pub mod procstat_redact;
pub mod prove_job;
mod refusal_tally;
pub mod retired;
pub mod send_consent;
mod serial_share;
pub mod spawn_instance;
pub(crate) mod stack_name;
mod stdout_deliver;
mod stdout_refused;
pub mod stdout_write;
mod store_errno;
pub mod store_order;
pub mod store_read;
pub mod store_write;
pub mod time;
pub mod tool_run;
pub mod tpm_owner;
pub mod tpm_vendor;
pub mod tty;
pub mod tty_table;
pub mod wait;
pub mod workbench_consent;
pub mod workbench_of;
pub use attest::sys_attest_status;
pub use battery::sys_battery_status;
pub use capability::{sys_cap_check, sys_cap_grant, sys_cap_revoke};
pub use debug::sys_mk_debug;
pub use device::{sys_device_claim, sys_device_list, sys_device_release};
pub use dispatch::dispatch_microkernel_syscall;
pub use dma::{sys_dma_import_surface, sys_dma_map, sys_dma_unimport_surface, sys_dma_unmap};
pub use enrol_dev_root::{sys_dev_root_confirm, sys_dev_root_request};
pub use futex::{sys_futex_wait, sys_futex_wake};
pub use install_source::sys_install_source;
pub use ipc::{sys_ipc_call, sys_ipc_recv, sys_ipc_reply, sys_ipc_send};
pub use irq::{sys_irq_ack, sys_irq_bind, sys_irq_poll, sys_irq_unbind};
pub use job::sys_job;
pub use kill::sys_kill;
pub use memory::{sys_mmap, sys_mprotect, sys_munmap};
pub use mmio::{sys_mmio_map, sys_mmio_unmap};
pub use numbers::*;
pub use pci::sys_pci_config_write;
pub use pio::{sys_pio_grant, sys_pio_read, sys_pio_release, sys_pio_write};
pub use proc_output::{sys_proc_error, sys_proc_output};
pub use proc_stdin::{sys_proc_input, sys_stdin_read};
pub use process::{sys_args, sys_exit, sys_set_tls, sys_thread_name, sys_thread_spawn, sys_yield};
pub use procstat::sys_proc_stat;
/// A program ended: its unsaid serial share count is said (serial_share.rs).
pub(crate) use serial_share::ended as serial_share_ended;
pub use time::{
    sys_clock_page, sys_time_adjust, sys_time_millis, sys_time_monotonic, sys_time_rtc,
};
pub use wait::sys_wait;
