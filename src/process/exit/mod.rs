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

//! Process exit: teardown, deferred finalize, device and surface release,
//! thread group ends, fault selection, postmortem retention, reaping, and
//! stopping a process running on another CPU.

mod devices;
mod end_note;
pub mod end_rule;
mod end_said;
pub mod end_said_rule;
mod ended_flagged;
mod exit_and_yield;
mod fault_group;
pub mod fault_select;
mod finalize;
mod forget;
mod group;
mod group_exit;
#[cfg(feature = "microkernel-setup-wizard")]
mod kept;
#[cfg(feature = "microkernel-setup-wizard")]
mod kept_table;
mod off_cpu;
mod park;
mod pending;
pub mod postmortem;
mod purge;
mod reap_evict;
mod reap_log;
mod reclaim;
mod stop_elsewhere;
mod surfaces;
mod teardown;
mod tool_children;

pub(crate) use ended_flagged::end_flagged;
pub use exit_and_yield::exit_and_yield;
pub(crate) use fault_group::alive;
pub use group_exit::{end_group_on_exception, end_group_on_exit, end_group_on_fault};
#[cfg(feature = "microkernel-setup-wizard")]
pub(crate) use kept::{keep_status_of, kept_status};
pub(crate) use park::{park as park_dead, park_if_ending};
pub(crate) use pending::drain as drain_pending_teardowns;
pub(crate) use purge::purge_for_new_pid;
pub(crate) use reap_log::{peek_exit_status, reap_exit_status, reap_exit_status_for};
pub(crate) use reclaim::reclaim_at_tick;
pub use teardown::teardown;
