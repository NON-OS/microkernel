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

//! The kernel calls the apps of the demo make, answered from one fixed machine
//! (`machine`) whose display mode and driver a test sets, so every screen is
//! drawn with values as long as those of a real boot. The libc files that make no
//! call (the procstat header, the worker handoff, the deadline) are mounted
//! as they are.

mod app;
mod attest;
pub mod boot_aggregate;
pub mod boot_attest;
pub mod boot_facts;
mod calls;
mod dev;
mod install_source;
mod jobs;
mod machine;
mod objects;
mod proc;
mod proc_types;
mod quiet;
pub mod scene;
mod seat;
mod settings_host;
mod surface;
mod time;
mod user_mem;

#[path = "../../../libc/src/thread/handoff.rs"]
mod handoff;
#[path = "../../../libc/src/procstat_header.rs"]
pub mod procstat_header;
#[path = "../../../libc/src/procstat_mem.rs"]
mod procstat_mem;
/// The names procstat_mem.rs reads the table through, answered by proc.rs.
mod procstat {
    pub use crate::proc::{mk_proc_stat, ProcStatEntry};
}

pub use app::*;
pub use attest::{
    entries as attest_entries, mk_attest_doc, mk_attest_entries, mk_attest_policy,
    mk_attest_status, parse_attest_policy, AttestPolicy, AttestStatus, PolicyTree,
    ATTEST_ENTRY_LEN, ATTEST_POLICY_LEN, ZK_PATH_ONLY, ZK_STARK,
};
pub use calls::{
    keeping, mk_boot_disk, mk_cap_check, mk_getpid, mk_ipc_call_timeout, mk_keeping,
    mk_service_lookup, mk_thread_group, mk_time_millis, mk_uptime_ms, nonos_display_dimensions,
    pass_ms,
};
pub use dev::{
    mk_dev_grant_confirm, mk_dev_grant_request, mk_local_sign, mk_local_sign_len, DEV_TAG_LEN,
};
pub use handoff::{Handoff, Look};
pub use install_source::*;
pub use jobs::*;
pub use machine::{mk_boot_census, show, CENSUS, OWN_PID};
pub use objects::*;
pub use proc::{
    mk_proc_stat, ProcStatEntry, ProcStatHeader, PROC_FLAG_DEBUG_WITHHELD, PROC_NAME_LEN,
};
pub use procstat_mem::mem_kb;
pub use quiet::*;
pub use seat::WorkerSeat;
pub use settings_host::{machine_key, DeviceRecord, MACHINE_KEY_NO_TPM, MACHINE_KEY_WRONG_STATE};
pub use surface::*;
pub use time::{mk_time_rtc, Deadline, RtcTime};

mod safe_forms;
pub use safe_forms::*;
