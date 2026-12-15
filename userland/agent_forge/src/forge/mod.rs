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

//! A project run: the plan, the attempts of each task, the merges and the ship,
//! every step recorded as an NTGE event the replay has accepted.

mod absent;
mod again;
mod allowances;
mod applied;
mod apply;
mod apply_last;
mod attempt;
mod audit;
mod build;
mod cargo;
mod carried;
mod city;
mod closed;
mod compose;
mod config;
mod error;
mod export;
mod extra;
mod feed;
mod feed_run;
mod feed_steps;
mod focus;
mod folder;
mod guard;
mod hall;
mod handler;
mod heat;
mod jury_run;
mod kept;
mod left;
mod limits;
mod links;
mod nearest;
mod nested;
mod new;
mod pay;
mod plan;
mod port;
mod posix;
mod posix_match;
mod posix_rules;
mod printed;
mod progress;
mod raised;
mod raiser;
mod rebound;
mod receipt;
mod recorder;
mod recorder_resume;
mod resume;
mod review;
mod run;
mod schedule;
mod setup;
mod shadow;
mod ship;
mod spec;
mod spec_judge;
mod split;
mod stderr;
mod steps;
mod syntax;
mod talk;
mod tidy;
mod told;
mod trace;
mod unimported;
mod unraised;
mod verify;

pub use absent::absent;
pub use again::{again, red, RETOLD, SAME, STILL};
pub use applied::Applied;
pub use audit::audit;
pub use build::{build_folder, project_name, Built};
pub use city::{keep, Kept, CITY_LOG_LIMIT};
pub use closed::closed;
pub use compose::compose;
pub use config::{Config, ATTEMPTS};
pub use error::ForgeError;
pub use export::{export, Exported};
pub use focus::focus;
pub use folder::{approved, code_of, keep_approved, lay_out, next_run};
pub use hall::{hall, run_shown, shown, HALL};
pub use handler::fresh;
pub use heat::heat;
pub use jury_run::JuryRun;
pub use nested::nested;
pub use new::new_project;
pub use plan::{folders, plan, single, Plan};
pub use port::unread;
pub use posix::{bare, bashisms};
pub use printed::printed;
pub use raised::raised;
pub use raiser::raiser;
pub use rebound::rebound;
pub use recorder::Recorder;
pub use resume::resume_project;
pub use review::SEALED_JUDGE;
pub use run::{run_project, Order, Outcome};
pub use shadow::shadows;
pub use spec::write_spec;
pub use stderr::stderr;
pub use talk::question;
pub use unimported::unimported;
pub use unraised::unraised;
