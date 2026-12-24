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

//! `nonos dev`: building an app on this machine. `nonos dev new NAME
//! LANGUAGE` starts one from a template (new.rs); `nonos dev build NAME`
//! compiles it here and tags it (build.rs, built.rs, run as a job by
//! jobs/dev_build.rs); `nonos dev run NAME` starts what it built (start.rs,
//! jobs/dev_run.rs); `nonos dev ask` moves a phrase of its manifest to
//! `may ask for` (ask.rs); `nonos dev grant` and `nonos dev confirm` give it a
//! capability at the console (grant.rs, confirm.rs); `nonos dev publish`
//! lists it in the Agora (publish.rs, devkey.rs, publish_job.rs, a job
//! from jobs/classify_builtin.rs), and the Marketplace window starts one
//! installed here (installed.rs, term/terminal/store_start.rs). `nonos dev
//! import NAME` hands the market the listing of an app published on
//! another machine (import.rs); once checked and enrolled it starts in
//! the release form (imported.rs, start_release.rs). `nonos dev prove NAME`
//! says what its build proves and what it does not (prove.rs).

mod app;
mod ask;
mod build;
mod built;
mod confirm;
mod devkey;
mod grant;
mod import;
mod imported;
mod installed;
mod new;
mod out;
mod prove;
mod publish;
mod publish_job;
mod publish_quote;
mod publish_read;
mod publish_said;
mod run;
mod sources;
mod start;
mod start_release;

pub use build::plan as build_plan;
pub use imported::{checked_home, imported_home};
pub use installed::installed;
pub use publish::prepare as publish_prepare;
pub use publish_job::PublishJob;
pub use run::run;
pub use start::start;
