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

mod app_choice;
mod capsule_boot;
mod dev_attest;
mod dev_proofs;
mod entry;
mod injected;
mod instance_spawn;
mod linux_jobs;
mod prove_job;
use instance_spawn::set_drain_priority as set_init_priority;
mod spawn_plan;
mod spawn_report;
mod supervisor;
#[cfg(feature = "nonos-capsule-driver-apple-hid")]
pub(crate) use supervisor::gave_up;
#[cfg(feature = "nonos-tool-selftest")]
mod tool_runs;
#[cfg(feature = "nonos-tool-selftest")]
mod tool_selftest;
#[cfg(feature = "nonos-tool-selftest")]
mod tool_wait;

pub(crate) use app_choice::{off as apps_off, tool_off as app_tool_off};
pub(crate) use app_choice::{window_off as app_window_off, PRESENT as APPS_PRESENT};
pub use entry::run_init;
pub(crate) use instance_spawn::has_pending as instance_spawns_pending;
pub(crate) use instance_spawn::raise_for_ending;
pub(crate) use instance_spawn::service as service_instance_spawns;
pub use instance_spawn::{request as request_instance, PendingApp};
pub(crate) use linux_jobs::has_pending as installs_pending;
pub(crate) use linux_jobs::service as service_installs;
pub(crate) use linux_jobs::{
    install_copying, install_copying_now, install_detail, install_ended, install_stage,
    install_tell, request_install, request_quiet_run, request_run, request_served_run,
    request_uninstall, run_waiting, Served, Stage, INSTALL_DETAIL_MAX,
};
pub(crate) use prove_job::{
    ask_for as prove_job_ask, has_pending as prove_job_pending, request as request_prove_job,
    service as service_prove_job, Caller as ProveCaller,
};
