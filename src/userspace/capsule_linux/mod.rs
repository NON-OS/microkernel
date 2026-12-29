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

//! The Linux personality capsule: its signed artifacts baked into the
//! kernel, and the spawn that admits them.

mod embed;
mod family;
mod install;
mod keep_rule;
mod role_spawn;
mod roles;
mod run_owner;
mod served_run;
mod served_run_rule;
mod served_word;
mod spawn;
mod state;
mod terminal;

pub(crate) use embed::LINUX_MANIFEST_BYTES;
pub use family::package_arg;
pub use install::{spawn_install, spawn_keep, spawn_run, spawn_terminal, spawn_uninstall};
pub use keep_rule::keeps;
pub use run_owner::{is_run_role, run_busy};
pub use served_run::{end_runs_of, note_launch, run_started};
pub use spawn::{spawn_linux_capsule, LINUX_CAPS};
pub use state::shared_state;
pub use terminal::{
    admit_terminal_run, end_terminal_runs_of, is_private_run, run_qwen_for_caller,
    terminal_run_gone,
};
