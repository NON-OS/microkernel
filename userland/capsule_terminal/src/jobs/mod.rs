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

pub mod box_app;
pub mod box_draw;
pub mod box_hold;
pub mod box_log;
pub mod box_missing;
pub mod box_screen;
mod box_wait;
mod capture;
pub use capture::After;
mod classify;
mod dev_build;
pub mod dev_gates;
pub mod dev_refused;
pub mod dev_refused_end;
mod dev_run;
mod env;
mod external;
mod external_io;
mod external_route;
mod external_stop;
pub mod front_ended;
mod hang_up;
pub mod job_said;
mod pause;
mod pipeline_job;
mod pipeline_stages;
mod pump;
mod pump_pipeline;
mod pump_shown;
mod reap;
mod stdin_cut;
mod stdin_queue;
pub mod stopped_said;
mod submit;
mod table;
mod tool_redirect;
pub mod tty;
mod work;

pub use classify::{is_job_command, is_store_tool, Verdict};
pub use env::JobEnv;
pub use hang_up::hang_up;
pub use pause::{latest, resume, suspend};
pub use pump::pump;
pub use stdin_queue::StdinQueue;
pub use submit::submit;
pub use table::{JobProgress, JobState, JobTable};
pub use work::JobWork;
