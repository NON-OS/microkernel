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

#![no_std]
pub mod acpi_measured;
pub mod admin;
pub mod attest;
pub mod attest_policy;
pub mod battery;
pub mod battery_low;
pub mod boot_aggregate;
pub mod boot_attest;
pub mod boot_census;
pub mod boot_facts;
pub mod boot_slots;
pub mod bringup;
pub mod broker;
pub mod caps;
mod capsule_load;
pub mod capsule_verify;
mod consent;
pub mod crypto;
pub mod data;
pub mod debug;
mod dev_grant;
pub mod device_secret;
pub mod enroll;
pub mod family_fact;
pub mod foreign;
pub mod foreign_fork;
pub mod foreign_frame;
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub mod foreign_signal;
pub mod graphics;
#[cfg(feature = "heap")]
pub mod heap;
pub mod install_source;
pub mod ipc;
mod local_sign;
pub mod mem;
#[cfg(feature = "panic-handler")]
mod panic;
pub mod peer;
pub mod private_write;
pub mod proc_output;
mod proc_spawn;
pub mod process;
pub mod procstat;
pub mod procstat_header;
pub mod procstat_mem;
mod prove;
mod seal;
pub mod send_consent;
pub mod slice;
pub mod spawn_instance;
pub mod store;
pub mod surface_registry;
mod syscall;
pub mod thread;
pub mod time;
pub mod tool_run;
pub mod toolchain;
mod tpm_owner;
pub mod tpm_vendor;
pub mod transport;
pub mod tty;
mod unistd;
pub mod user_obj;
pub mod wait;
mod workbench_consent;
mod workbench_of;
pub use acpi_measured::{mk_acpi_measured, ACPI_MEASURED_LEN};
pub use admin::{
    mk_admin_policy_push, mk_admin_reboot, mk_admin_shutdown, power_off, power_restart,
};
pub use attest::{
    attest_status, attest_status_into, mk_attest_doc, mk_attest_entries, mk_attest_policy,
    mk_attest_status, mk_log_tail, AttestStatus, ATTEST_DOC_REFUSED, ATTEST_ENTRY_LEN,
    ZK_PATH_ONLY, ZK_STARK,
};
pub use attest_policy::{parse_attest_policy, AttestPolicy, PolicyTree, ATTEST_POLICY_LEN};
pub use battery::{mk_battery_state, mk_battery_status, on_low_battery};
pub use battery_low::{battery_low, LOW_BATTERY_REST_MS, LOW_PERCENT};
pub use boot_census::mk_boot_census;
pub use bringup::{
    bring_up, recv_ready, say_absent, start_driver, start_driver_until, EXIT_ABSENT, EXIT_GAVE_UP,
};
pub use broker::*;
pub use caps::{
    call_refusal, cap_copy, cap_delete, cap_identify, cap_mint, cap_move, cap_revoke, ep_call,
    ep_receive, ep_reply, ep_reply_receive, ep_send, mk_cap_check, mk_cap_grant, mk_cap_revoke,
    mk_file_root, ntf_signal, ntf_wait, object_new, refusal_words, EpReceived, ObjectCall, FOREVER,
    KIND_ENDPOINT, KIND_NOTIFICATION,
};
pub use capsule_load::{mk_capsule_load, CapsuleLoadRequest};
pub use capsule_verify::{mk_capsule_verify, CapsuleVerifyRequest, CapsuleVerifySummary};
pub use consent::{
    mk_dev_root_confirm, mk_dev_root_local, mk_local_consent_grant, mk_local_consent_revoke,
    mk_local_restore,
};
pub use crypto::{
    aad_frame_body, crypto_decrypt, crypto_decrypt_aad, crypto_encrypt, crypto_encrypt_aad,
    crypto_hash, crypto_hkdf_sha256, crypto_hmac_sha256, crypto_keccak256, crypto_machine_key,
    crypto_random, crypto_x25519_public, crypto_x25519_shared, decrypt_aad_into, decrypt_into,
    encrypt_aad_into, encrypt_into, hash_into, hkdf_sha256_into, hmac_sha256, hmac_sha256_into,
    keccak256, keccak256_into, machine_key, random_fill, x25519_public, x25519_public_into,
    x25519_shared, x25519_shared_into, AEAD_MAX_AAD, AEAD_TAG, MACHINE_KEY_LABEL_MAX,
    MACHINE_KEY_NO_TPM, MACHINE_KEY_WRONG_STATE,
};
pub use data::{
    mk_data_import, mk_data_import_read, mk_data_read, mk_data_read_peer, mk_data_remove,
    mk_data_stat, mk_data_volume_passphrase, mk_drive_proof, mk_drive_read,
};
pub use debug::mk_debug;
pub use dev_grant::*;
pub use family_fact::{
    mk_family_argv, mk_family_generation, mk_family_holds, FAMILY_KIND_LOCAL, FAMILY_KIND_PUBLISHER,
};
pub use foreign::{
    mk_foreign_exec, mk_foreign_reply, mk_foreign_resume, mk_foreign_spawn, mk_foreign_start,
    mk_foreign_thread, mk_foreign_wait,
};
pub use foreign_fork::{mk_foreign_fork, mk_foreign_fork_at};
pub use foreign_frame::{ForeignFrame, FOREIGN_NR_DIED, FOREIGN_NR_INTERRUPTED};
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub use foreign_signal::*;
pub use graphics::{nonos_display_dimensions, nonos_display_physical_mm, nonos_display_refusal};
#[cfg(feature = "heap")]
pub use heap::exports::*;
pub use install_source::{
    mk_install_source, mk_install_source_size, INSTALL_SOURCE_BOOT_ROOT_RECORD,
    INSTALL_SOURCE_BOOT_TRAILER, INSTALL_SOURCE_FIRMWARE_FIRST, INSTALL_SOURCE_FIRMWARE_LICENCE,
    INSTALL_SOURCE_FLOOR_APPROVAL, INSTALL_SOURCE_KERNEL_APPROVAL, INSTALL_SOURCE_KERNEL_IMAGE,
    INSTALL_SOURCE_LOADER_IMAGE,
};
pub use ipc::{
    ipc_call, ipc_recv, ipc_recv_from, ipc_recv_req, ipc_reply, ipc_reply_to, ipc_send,
    ipc_send_to_pid, mk_ipc_call, mk_ipc_call_timeout, mk_ipc_recv, mk_ipc_recv_from,
    mk_ipc_recv_from_at, mk_ipc_reply, mk_ipc_send, mk_ipc_send_to_pid, mk_service_lookup,
    mk_service_register,
};
pub use local_sign::*;
pub use mem::{mk_mmap, mk_munmap};
pub use private_write::mk_private_write;
pub use proc_output::{mk_proc_input, mk_proc_output, mk_stdin_read};
pub use proc_spawn::{mk_proc_spawn, ProcSpawnRequest};
pub use process::{
    mk_args, mk_caps_of, mk_getpid, mk_job, mk_kill, mk_pid_alive, mk_wait, ARGV_BYTES_MAX,
    JOB_CONTINUE, JOB_STOP,
};
pub use process::{CAPS_OF_APP_INSTALL, CAPS_OF_SPAWN_WINDOW};
pub use procstat::{mk_proc_stat, ProcStatEntry, PROC_FLAG_DEBUG_WITHHELD, PROC_NAME_LEN};
pub use procstat_header::ProcStatHeader;
pub use procstat_mem::mem_kb;
pub use prove::{mk_prove_job, PROVE_JOB_DELIVER, PROVE_JOB_PROVE, PROVE_JOB_RECEIPT};
pub use seal::{mk_seal_drop, mk_seal_note, mk_seal_peek, mk_seal_read, mk_seal_read_live};
pub use seal::{SEAL_APP_ID, SEAL_DIAG};
pub use send_consent::{mk_send_consent_ask, mk_send_consent_redeem, mk_send_consent_take};
pub use slice::bytes::mk_thread_group;
pub use spawn_instance::mk_spawn_instance;
pub use store::{
    keeping, mk_boot_disk, mk_data_handover, mk_keeping, mk_store_read, mk_store_write,
};
pub use surface_registry::{
    decode_delivery, delivery_window, Delivered, DELIVERY_FLAG_WINDOW, DELIVERY_HDR_LEN,
    DELIVERY_LEN, DELIVERY_LEN_V1, DELIVERY_MAGIC, DELIVERY_VERSION, DELIVERY_WINDOW_OFFSET,
};
pub use surface_registry::{
    input_abs_scale, mk_display_vsync_wait, mk_input_event_drain, mk_input_event_post,
    mk_input_event_wait, mk_surface_attach, mk_surface_fence_release, mk_surface_fence_wait,
    mk_surface_present, mk_surface_present_rect, mk_surface_register, mk_surface_release,
    mk_surface_share, mk_surface_share_to, InputEvent, SurfaceDescriptor, INPUT_ABS_MAX,
    INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP, INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP,
    INPUT_KIND_PAD_AXIS, INPUT_KIND_PAD_BUTTON_DOWN, INPUT_KIND_PAD_BUTTON_UP,
    INPUT_KIND_POINTER_ABS, INPUT_KIND_POINTER_REL, INPUT_KIND_TOUCH, INPUT_KIND_WHEEL,
    SURFACE_FORMAT_ARGB8888,
};
pub use syscall::{call_raw as syscall_raw, mk_syscall_raw, TRAP as SYSCALL_TRAP};
pub use thread::{
    mk_thread_name_get, mk_thread_name_set, mk_thread_spawn, Handoff, Look, WorkerSeat,
    THREAD_LABEL_LEN, WORKER_STACK,
};
pub use time::{
    mk_time_adjust, mk_time_millis, mk_time_rtc, mk_uptime_ms, time_rtc, time_rtc_into, Deadline,
    RtcTime,
};
pub use tool_run::{mk_tool_run, mk_tool_run_env};
pub use tpm_owner::{
    mk_tpm_owner_seal, mk_tpm_owner_state, TPM_FLOOR_PAIR_OURS, TPM_LOCKOUT_AUTH_SET,
    TPM_OWNER_AUTH_SET, TPM_OWNER_CONSENT,
};
pub use tpm_vendor::{mk_tpm_vendor, TPM_VENDOR_LEN};
pub use tty::{
    mk_tty_query, mk_tty_set, TAG_BOX, TAG_STDERR, TAG_STDOUT, TTY_STDERR, TTY_STDIN, TTY_STDOUT,
};
pub use unistd::{mk_exit, mk_idle_ms, mk_yield};
pub use user_obj::{mk_user_obj_drop, mk_user_obj_put, mk_user_obj_read, mk_user_obj_size};
pub use workbench_consent::{
    mk_ask_workbench_allow, mk_ask_workbench_create, mk_ask_workbench_cred, mk_ask_workbench_grant,
    mk_workbench_consent_apply, mk_workbench_consent_withdraw, ConsentAnswer, ConsentTicket,
};
pub use workbench_of::{mk_workbench_of, WorkbenchOf};
