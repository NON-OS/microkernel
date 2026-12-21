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

//! The capsule install step: admission, cap install, ELF load, inbox setup,
//! priority, the place of a child asked again, settling, the spawn log and
//! trace, and the local and copy install forms, behind `install` and
//! `InstallParams`.

mod admit;
pub(crate) mod copy;
mod install;
mod install_caps;
mod load_elf_into_pid;
pub(crate) mod local;
mod local_finish;
mod measured_bytes;
mod own_inboxes;
mod params;
mod parent_live;
mod place;
mod priority;
mod priority_vm;
mod settle;
mod spawn_log;
mod staged_run;
mod tool_finish;
mod trace;

pub(crate) use install::spawn_measured;
pub(super) use params::InstallParams;
pub(crate) use staged_run::StagedRun;
