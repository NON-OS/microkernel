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

//! `purge_for_new_pid`: clears postmortem, reap log, transport holder and
//! block volume holder state a reused pid would otherwise inherit.

/// Drop everything a freshly allocated pid would inherit from a dead one.
pub(crate) fn purge_for_new_pid(pid: crate::process::core::Pid) {
    super::postmortem::purge_for_new_pid(pid);
    super::reap_log::purge_for_new_pid(pid);
    crate::services::lifecycle::forget_transport_holder(pid);
    crate::fs::blockfs_volume::state::forget_holder(pid);
    crate::fs::toolchains::forget_reader(pid);
    // Only told: a staged run is charged to an account, never to a pid.
    crate::syscall::microkernel::capsule_load::stage::check_reused(pid);
}
